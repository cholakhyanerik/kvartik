//! Два устройства путём копии (задача 174): база каждого — строки, как они
//! лежат в IndexedDB; правки — командами ядра и тем же путём, что у хранилища
//! окна (`fields::stamp`, как `Writes::update`); обмен — `collect → pack →
//! seal → open → read → merge`, в обе стороны. Код передачи ложится тем же
//! `merge` (`store::backup::restore`), поэтому его путь здесь — тот же.
//! После обмена в обе стороны обе базы — одни и те же строки.

use std::collections::BTreeMap;

use super::*;
use crate::format::fields::stamp;
use crate::format::{decode, encode};
use crate::i18n::Lang;
use crate::model::attachment::{Attachment, FileBytes};
use crate::model::client::{Client, ClientData};
use crate::model::country::Country;
use crate::model::document::{DocKind, Document, DocumentData, Item, Payment};
use crate::model::ledger::{Flow, Nature, Operation, OperationData, Proof};
use crate::model::money::{Currency, Money};
use crate::model::profile::ProfileData;
use crate::model::text::{Line, Lines};

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn line(text: &str) -> Line {
    Line::new(text).expect("годный текст")
}

fn day(month: u8, day: u8) -> Date {
    Date::new(2026, month, day).expect("дата")
}

/// База устройства: записи по виду и идентификатору — строкой базы.
#[derive(Clone, Default, PartialEq, Debug)]
struct Base(BTreeMap<(String, String), String>);

impl Base {
    /// Новая запись — как `Writes::insert`.
    fn insert<T: Stored>(&mut self, record: &T) {
        self.0.insert(
            (T::KIND.to_owned(), record.meta().id().to_string()),
            encode(record),
        );
    }

    /// Правка — как `Writes::update`: с моментами полей против записи базы.
    fn update<T: Stored>(&mut self, after: &T) {
        let key = (T::KIND.to_owned(), after.meta().id().to_string());
        let next = encode(after);
        let text = self
            .0
            .get(&key)
            .and_then(|before| stamp(T::KIND, before, &next))
            .unwrap_or(next);
        self.0.insert(key, text);
    }

    fn get<T: Stored>(&self, id: RecordId) -> T {
        decode(&self.0[&(T::KIND.to_owned(), id.to_string())]).expect("запись базы читается")
    }

    fn all<T: Stored>(&self) -> Vec<T> {
        self.0
            .iter()
            .filter(|((kind, _), _)| kind == T::KIND)
            .map(|(_, text)| decode(text).expect("запись базы читается"))
            .collect()
    }

    fn raws(&self) -> Vec<Raw<'_>> {
        self.0
            .iter()
            .map(|((kind, id), text)| Raw {
                kind,
                id,
                text: Some(text),
            })
            .collect()
    }

    /// Копия базы — файлом: `collect → pack → seal`. Шифра в ядре нет, и
    /// «шифротекст» — сам сжатый текст, как в тестах копии.
    fn backup(&self) -> String {
        let collected = collect(KINDS, self.raws()).expect("собрано");
        assert_eq!(
            collected.unreadable(),
            [] as [String; 0],
            "нечитаемое в копии"
        );
        let header = Header::new("0.0.285", at(9_000_000));
        let lock = Lock::new(600_000, (0..16).collect(), (100..112).collect()).expect("замок");
        seal(&header, &lock, &pack(&header, collected.entries()))
    }

    /// Восстановить копию `file`: `open → read → merge` и записи слияния —
    /// в базу. Сколько записей легло.
    fn restore(&mut self, file: &str) -> usize {
        let sealed = open(file).expect("файл открывается");
        let entries = read(KINDS, &sealed, sealed.ciphertext()).expect("записи читаются");
        let raws: Vec<(String, String, String)> = self
            .0
            .iter()
            .map(|((kind, id), text)| (kind.clone(), id.clone(), text.clone()))
            .collect();
        let merge = merge(
            KINDS,
            &entries,
            raws.iter().map(|(kind, id, text)| Raw {
                kind,
                id,
                text: Some(text),
            }),
            Scope::Whole,
        )
        .expect("слито");
        let writes: Vec<((String, String), String)> = merge
            .writes()
            .map(|entry| {
                (
                    (entry.kind().to_owned(), entry.meta().id().to_string()),
                    entry.stored(),
                )
            })
            .collect();
        let count = writes.len();
        self.0.extend(writes);
        count
    }

    /// Сколько записей копии `file` слияние назовёт новыми, заменёнными
    /// и уже бывшими здесь, и сколько их в копии — без записи в базу.
    fn counts(&self, file: &str) -> (usize, usize, usize, usize) {
        let sealed = open(file).expect("файл открывается");
        let entries = read(KINDS, &sealed, sealed.ciphertext()).expect("записи читаются");
        let merge = merge(KINDS, &entries, self.raws(), Scope::Whole).expect("слито");
        (
            merge.added(),
            merge.updated(),
            merge.unchanged(),
            entries.len(),
        )
    }

    /// Записи слияния — в базу; `scope` — что принёс код (все ли записи).
    fn land(&mut self, entries: &[Entry], scope: Scope) {
        let raws: Vec<(String, String, String)> = self
            .0
            .iter()
            .map(|((kind, id), text)| (kind.clone(), id.clone(), text.clone()))
            .collect();
        let merge = merge(
            KINDS,
            entries,
            raws.iter().map(|(kind, id, text)| Raw {
                kind,
                id,
                text: Some(text),
            }),
            scope,
        )
        .expect("слито");
        let writes: Vec<((String, String), String)> = merge
            .writes()
            .map(|entry| {
                (
                    (entry.kind().to_owned(), entry.meta().id().to_string()),
                    entry.stored(),
                )
            })
            .collect();
        self.0.extend(writes);
    }

    /// Код передачи всех записей этой базы в `to` — тем путём, что у окна
    /// (`ui/sync.rs`): код изменений текстом кусками, как из мессенджера,
    /// и код файлов серией; «шифр» — байты как есть, как в тестах кода.
    fn code_to(&self, to: &mut Base) {
        use crate::format::sync;
        let lock = Lock::new(600_000, (0..16).collect(), (100..112).collect()).expect("замок");
        let device = RecordId::random();
        let picked = sync::pick(self.raws(), None).expect("код собран");
        let header = sync::Header::new("0.0.285", at(9_000_000), device, None);
        let code = sync::seal(
            &lock,
            &sync::pack(&header, picked.entries()).expect("помещается"),
        );
        let text = sync::text_parts(&code, 7).join("\n");
        let mut collector = sync::Collector::default();
        for frame in sync::frames_in_text(&text) {
            collector.take(frame.expect("кадр"));
        }
        let whole = collector.whole().expect("код собран из текста");
        let sealed = sync::open(&whole).expect("код открывается");
        let read = sync::read(&sealed, sealed.ciphertext()).expect("код читается");
        to.land(read.entries(), Scope::Whole);
        let files = sync::pick_files(self.raws(), None).expect("файлы собраны");
        let header = sync::Header::new("0.0.285", at(9_000_001), device, None).for_files();
        let code = sync::seal(
            &lock,
            &sync::pack(&header, files.entries()).expect("помещается"),
        );
        let mut series = sync::Series::default();
        for part in sync::segments(&code, 8) {
            series.take(&part).expect("часть серии");
        }
        let whole = series.whole().expect("серия собрана");
        let sealed = sync::open_series(&whole).expect("серия открывается");
        let read = sync::read(&sealed, sealed.ciphertext()).expect("серия читается");
        to.land(read.entries(), Scope::Part);
    }

    /// Код «с дня» в `to` только с записями, которые выбирает `keep` (вид
    /// и идентификатор): то, что пришло бы кодом от устройства, где из
    /// остального за эти дни ничего не менялось.
    fn code_only_to(&self, to: &mut Base, keep: impl Fn(&str, &str) -> bool) {
        use crate::format::sync;
        let lock = Lock::new(600_000, (0..16).collect(), (100..112).collect()).expect("замок");
        let since = at(1);
        let raws = self.raws().into_iter().filter(|raw| keep(raw.kind, raw.id));
        let picked = sync::pick(raws, Some(since)).expect("код собран");
        let header = sync::Header::new("0.0.294", at(9_000_000), RecordId::random(), Some(since));
        let code = sync::seal(
            &lock,
            &sync::pack(&header, picked.entries()).expect("помещается"),
        );
        let sealed = sync::open(&code).expect("код открывается");
        let read = sync::read(&sealed, sealed.ciphertext()).expect("код читается");
        to.land(read.entries(), Scope::Part);
    }

    /// Код с изменениями с момента `since` в `to` — без файлов: записи,
    /// изменённые раньше, он не несёт ([`Scope::Part`]).
    fn code_since_to(&self, to: &mut Base, since: Timestamp) {
        use crate::format::sync;
        let lock = Lock::new(600_000, (0..16).collect(), (100..112).collect()).expect("замок");
        let picked = sync::pick(self.raws(), Some(since)).expect("код собран");
        let header = sync::Header::new("0.0.286", at(9_000_000), RecordId::random(), Some(since));
        let code = sync::seal(
            &lock,
            &sync::pack(&header, picked.entries()).expect("помещается"),
        );
        let sealed = sync::open(&code).expect("код открывается");
        let read = sync::read(&sealed, sealed.ciphertext()).expect("код читается");
        to.land(read.entries(), Scope::Part);
    }
}

/// Путь обмена: копией файлом или кодом передачи (тот же `merge`, другой
/// путь до него — задача 174, «в обе стороны — копией и кодом»).
#[derive(Clone, Copy, Debug)]
enum Way {
    Backup,
    Code,
}

/// Обмен в обе стороны: `a` — в `b`, потом `b` — в `a`.
fn exchange_by(way: Way, a: &mut Base, b: &mut Base) {
    match way {
        Way::Backup => {
            let from_a = a.backup();
            b.restore(&from_a);
            let from_b = b.backup();
            a.restore(&from_b);
        }
        Way::Code => {
            a.code_to(b);
            b.code_to(a);
        }
    }
}

/// Всё с `from` — в `to`, в одну сторону: копией или кодом всех записей.
fn send_by(way: Way, from: &Base, to: &mut Base) {
    match way {
        Way::Backup => {
            to.restore(&from.backup());
        }
        Way::Code => from.code_to(to),
    }
}

/// Обмен в обе стороны копией.
fn exchange(a: &mut Base, b: &mut Base) {
    exchange_by(Way::Backup, a, b);
}

/// Общее начало обоих устройств: клиент — в базе, профиль — у окна.
struct Start {
    client: Client,
    profile: ProfileData,
    base: Base,
}

fn start() -> Start {
    let client = Client::create(
        ClientData {
            name: line("Acme LLC"),
            country: Some(Country::ARMENIA),
            address: Lines::default(),
            tin: None,
            tax_id: Line::default(),
            currency: Some(Currency::Amd),
            lang: Some(Lang::Ru),
            payment_days: None,
        },
        at(500),
    )
    .expect("годный клиент");
    let mut profile = ProfileData::default();
    profile.name.ru = line("ИП Арам Петросян");
    let mut base = Base::default();
    base.insert(&client);
    Start {
        client,
        profile,
        base,
    }
}

fn invoice_data(client: &Client, amount: i64) -> DocumentData {
    DocumentData {
        kind: DocKind::Invoice,
        client: client.id(),
        lang: Lang::Ru,
        currency: Currency::Amd,
        date: day(11, 5),
        service_date: day(11, 5),
        due: None,
        items: vec![Item {
            text: line("Консультация"),
            quantity_e3: 1_000,
            price: amount,
        }],
        basis: None,
        recurring: None,
        rate: None,
        activity: None,
        income_kind: None,
        basis_issue: None,
    }
}

/// Выпустить черновик `draft` на устройстве `base` — номер по его базе.
fn issue(base: &mut Base, start: &Start, draft: &Document, now: i64) -> Document {
    let documents: Vec<Document> = base.all();
    let issued = draft
        .issue(
            &documents,
            0,
            Some(&start.profile),
            Some(None),
            &start.client,
            at(now),
        )
        .expect("выпущен");
    base.update(&issued);
    issued
}

fn totals(documents: &[Document]) -> Vec<i64> {
    let mut totals: Vec<i64> = documents
        .iter()
        .filter(|document| document.issued().is_some())
        .map(|document| document.total().expect("итог").minor())
        .collect();
    totals.sort_unstable();
    totals
}

/// Случай 1 человека: черновик 100 000 ֏ выпустил ноутбук (PDF ушёл клиенту),
/// телефон — тот же черновик позже, поправленный на 200 000 ֏. Оба —
/// № 2026-001. После обмена в обе стороны у обоих — оба выпуска: под
/// идентификатором черновика один, другой — развилкой со ссылкой на него;
/// номер назван повтором, следующий — 2026-002, доход — оба, а обе базы —
/// одни и те же строки. До 0.0.285 оставался поздний, и выпуск ноутбука
/// пропадал.
#[test]
fn two_issues_of_one_draft_both_stay() {
    for way in [Way::Backup, Way::Code] {
        two_issues_of_one_draft_both_stay_by(way);
    }
}

fn two_issues_of_one_draft_both_stay_by(way: Way) {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let mut phone = laptop.clone();
    issue(&mut laptop, &start, &draft, 2_000);
    let edited = draft
        .edit(invoice_data(&start.client, 200_000), at(3_000))
        .expect("правится")
        .expect("изменён");
    phone.update(&edited);
    issue(&mut phone, &start, &edited, 4_000);

    exchange_by(way, &mut laptop, &mut phone);

    assert_eq!(laptop, phone, "базы разошлись");
    let documents: Vec<Document> = laptop.all();
    assert_eq!(totals(&documents), [100_000, 200_000], "выпуск пропал");
    let numbers: Vec<String> = documents
        .iter()
        .filter_map(|document| document.number().map(|n| n.to_string()))
        .collect();
    assert_eq!(numbers, ["2026-001", "2026-001"]);
    assert_eq!(
        Document::repeated_numbers(&documents),
        [(DocKind::Invoice, documents[0].number().expect("номер"))]
    );
    assert_eq!(
        Document::next_number(&documents, DocKind::Invoice, 2026).map(|n| n.to_string()),
        Some("2026-002".to_owned())
    );
    let twins = Document::issued_twice(&documents);
    assert_eq!(twins.len(), 1, "пара не названа");
    assert_eq!(twins[0].len(), 2);
    let fork = documents
        .iter()
        .find(|document| document.id() != draft.id())
        .expect("развилка");
    assert_eq!(fork.twin(), Some(draft.id()));
    // Повтор слияния той же копии ничего не меняет.
    let again = laptop.clone();
    assert_eq!(phone.restore(&again.backup()), 0, "повтор что-то записал");
    assert_eq!(laptop, phone);
}

/// Три устройства выпустили один черновик тремя суммами и обменялись
/// в разном порядке: у всех — три выпуска, ни один не дважды. Под
/// идентификатором черновика — выпуск по самой записи, а не поздний: иначе
/// поздняя правка выпуска, уже лёгшего развилкой, вернула бы его под черновик,
/// и он стал бы двумя.
#[test]
fn three_issues_of_one_draft_stay_three() {
    for way in [Way::Backup, Way::Code] {
        three_issues_of_one_draft_stay_three_by(way);
    }
}

fn three_issues_of_one_draft_stay_three_by(way: Way) {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut a = start.base.clone();
    a.insert(&draft);
    let (mut b, mut c) = (a.clone(), a.clone());
    for (base, amount, now) in [
        (&mut a, 100_000, 2_000),
        (&mut b, 200_000, 3_000),
        (&mut c, 300_000, 4_000),
    ] {
        let edited = draft
            .edit(invoice_data(&start.client, amount), at(now - 500))
            .expect("правится")
            .unwrap_or_else(|| draft.clone());
        base.update(&edited);
        issue(base, &start, &edited, now);
    }
    exchange_by(way, &mut a, &mut b);
    // `c` правит свой выпуск позже всех — оплатой — и обменивается с `a`.
    let own: Document = c.get(draft.id());
    let paid = own
        .add_payment(
            Payment {
                date: day(11, 20),
                amount: 300_000,
            },
            at(9_000),
        )
        .expect("оплата");
    c.update(&paid);
    exchange_by(way, &mut c, &mut a);
    exchange_by(way, &mut a, &mut b);
    exchange_by(way, &mut b, &mut c);
    assert_eq!(a, b, "a и b разошлись");
    assert_eq!(b, c, "b и c разошлись");
    let documents: Vec<Document> = a.all();
    assert_eq!(
        totals(&documents),
        [100_000, 200_000, 300_000],
        "выпуски: не три"
    );
    let paid_one = documents
        .iter()
        .find(|document| document.total().ok() == Some(Money::new(300_000, Currency::Amd)))
        .expect("выпуск c");
    assert_eq!(paid_one.payments().len(), 1, "оплата выпуска c пропала");
}

/// BUG-002 проверки человека (2026-12-14): общая история 2026-001…015, оба
/// устройства выпустили 2026-016 разным клиентам — из разных черновиков. Это
/// не дефект, а обещание «Несколько устройств»: после слияния оба целы,
/// повтор назван, следующий номер — 2026-017.
#[test]
fn the_same_number_from_two_drafts_keeps_both() {
    for way in [Way::Backup, Way::Code] {
        the_same_number_from_two_drafts_keeps_both_by(way);
    }
}

fn the_same_number_from_two_drafts_keeps_both_by(way: Way) {
    let start = start();
    let mut laptop = start.base.clone();
    for n in 0..15 {
        let draft = Document::create(invoice_data(&start.client, 10_000 + n), at(1_000 + n))
            .expect("черновик");
        laptop.insert(&draft);
        issue(&mut laptop, &start, &draft, 1_100 + n);
    }
    let mut phone = laptop.clone();
    let mine = Document::create(invoice_data(&start.client, 50_000), at(2_000)).expect("черновик");
    laptop.insert(&mine);
    issue(&mut laptop, &start, &mine, 2_100);
    let theirs =
        Document::create(invoice_data(&start.client, 70_000), at(3_000)).expect("черновик");
    phone.insert(&theirs);
    issue(&mut phone, &start, &theirs, 3_100);

    exchange_by(way, &mut laptop, &mut phone);

    assert_eq!(laptop, phone, "базы разошлись");
    let documents: Vec<Document> = laptop.all();
    assert_eq!(documents.len(), 17);
    let sixteen: Vec<i64> = documents
        .iter()
        .filter(|document| document.number().map(|n| n.to_string()).as_deref() == Some("2026-016"))
        .map(|document| document.total().expect("итог").minor())
        .collect();
    assert_eq!(sixteen.len(), 2, "один из 2026-016 пропал");
    assert_eq!(Document::repeated_numbers(&documents).len(), 1);
    assert_eq!(
        Document::next_number(&documents, DocKind::Invoice, 2026).map(|n| n.to_string()),
        Some("2026-017".to_owned())
    );
    assert!(
        Document::issued_twice(&documents).is_empty(),
        "разные черновики — не развилка"
    );
}

fn expense(text: &str) -> OperationData {
    OperationData {
        flow: Flow::Expense,
        date: day(11, 10),
        paid: None,
        amount: Money::new(80_000, Currency::Amd),
        rate: None,
        text: line(text),
        client: None,
        supplier: line("«Վեբ» ՍՊԸ"),
        proof: Some(Proof::TaxInvoice),
        nature: Some(Nature::Ordinary),
        cost: None,
        activity: None,
        income_kind: None,
        attachments: Vec::new(),
    }
}

fn pdf(text: &str) -> FileBytes {
    FileBytes::new(format!("%PDF-1.4 {text}").into_bytes()).expect("годный PDF")
}

/// Приложить файл к записи `operation` на устройстве `base` — как форма
/// книги (`Operation::save`).
fn attach(base: &mut Base, operation: RecordId, name: &str, now: i64) {
    let known: Operation = base.get(operation);
    let saved = Operation::save(
        Some(&known),
        known.data().clone(),
        vec![(name.to_owned(), pdf(name))],
        at(now),
    )
    .expect("сохранено");
    for file in &saved.added {
        base.insert(file);
    }
    base.update(&saved.operation.expect("запись изменилась"));
}

/// Случай 2 человека: к расходу 80 000 ֏ телефон приложил чек.pdf, ноутбук —
/// квитанция.pdf. После обмена в обе стороны у расхода оба файла, и ни одной
/// записи файла без своей операции; файл, убранный на одном устройстве,
/// после обмена убран и на другом. До 0.0.285 список брался у стороны,
/// правившей его позже, и чек оставался записью ни к чему не приложенной.
#[test]
fn files_of_one_expense_are_united() {
    for way in [Way::Backup, Way::Code] {
        files_of_one_expense_are_united_by(way);
    }
}

fn files_of_one_expense_are_united_by(way: Way) {
    let start = start();
    let operation = Operation::create(expense("Хостинг"), at(1_000)).expect("годна");
    let mut laptop = start.base.clone();
    laptop.insert(&operation);
    let mut phone = laptop.clone();
    attach(&mut phone, operation.id(), "чек.pdf", 2_000);
    attach(&mut laptop, operation.id(), "квитанция.pdf", 3_000);

    exchange_by(way, &mut laptop, &mut phone);

    assert_eq!(laptop, phone, "базы разошлись");
    let merged: Operation = laptop.get(operation.id());
    let names: Vec<&str> = merged
        .data()
        .attachments
        .iter()
        .map(|file| file.name.as_str())
        .collect();
    assert_eq!(names.len(), 2, "файлы: {names:?}");
    assert!(names.contains(&"чек.pdf") && names.contains(&"квитанция.pdf"));
    let files: Vec<Attachment> = laptop.all();
    let listed: Vec<RecordId> = merged
        .data()
        .attachments
        .iter()
        .map(|file| file.id)
        .collect();
    for file in &files {
        assert!(
            file.is_removed() || listed.contains(&file.id()),
            "файл {} ни к чему не приложен",
            file.id()
        );
    }

    // Ноутбук убирает чек — после обмена он убран и на телефоне.
    let known: Operation = laptop.get(operation.id());
    let mut data = known.data().clone();
    let receipt = data
        .attachments
        .iter()
        .position(|file| file.name.as_str() == "чек.pdf")
        .expect("чек в записи");
    let dropped = data.attachments.remove(receipt).id;
    let saved = Operation::save(Some(&known), data, Vec::new(), at(5_000)).expect("сохранено");
    laptop.update(&saved.operation.expect("запись изменилась"));
    let file: Attachment = laptop.get(dropped);
    laptop.update(&file.remove(at(5_000)).expect("убран"));

    exchange_by(way, &mut laptop, &mut phone);

    assert_eq!(laptop, phone, "базы разошлись после уборки");
    let merged: Operation = phone.get(operation.id());
    assert_eq!(merged.data().attachments.len(), 1, "убранный файл вернулся");
    let file: Attachment = phone.get(dropped);
    assert!(file.is_removed(), "на телефоне чек не убран");
}

/// Файлов после слияния больше десяти: предел — только у добавления в форме
/// (решение человека 2026-12-14), а слитая запись — с одиннадцатью, и новый
/// файл к ней не ложится, пока лишние не убраны.
#[test]
fn eleven_files_after_a_merge_are_kept() {
    for way in [Way::Backup, Way::Code] {
        eleven_files_after_a_merge_are_kept_by(way);
    }
}

fn eleven_files_after_a_merge_are_kept_by(way: Way) {
    let start = start();
    let operation = Operation::create(expense("Хостинг"), at(1_000)).expect("годна");
    let mut laptop = start.base.clone();
    laptop.insert(&operation);
    let mut phone = laptop.clone();
    for n in 0..6_i64 {
        attach(
            &mut laptop,
            operation.id(),
            &format!("ноутбук-{n}.pdf"),
            2_000 + n,
        );
        attach(
            &mut phone,
            operation.id(),
            &format!("телефон-{n}.pdf"),
            3_000 + n,
        );
    }
    exchange_by(way, &mut laptop, &mut phone);
    assert_eq!(laptop, phone, "базы разошлись");
    let merged: Operation = laptop.get(operation.id());
    assert_eq!(merged.data().attachments.len(), 12, "файл пропал");
    let refused = Operation::save(
        Some(&merged),
        merged.data().clone(),
        vec![("ещё.pdf".to_owned(), pdf("ещё"))],
        at(9_000),
    );
    assert_eq!(
        refused.err(),
        Some(crate::model::ledger::OperationError::Attachments)
    );
    // Без нового файла запись сохраняется: правка суммы с двенадцатью файлами.
    let mut data = merged.data().clone();
    data.amount = Money::new(81_000, Currency::Amd);
    assert!(Operation::save(Some(&merged), data, Vec::new(), at(9_100)).is_ok());
}

/// Две оплаты одного счёта, отмеченные на двух устройствах между обменами, —
/// обе; убранная на одном — убрана и на другом, а «Вернуть» — та же отметка.
/// Одна оплата, отмеченная на обоих, — две: переплату карточка называет
/// (`Doubts`), и лишнюю человек уберёт (решение человека 2026-12-14).
#[test]
fn payments_from_two_devices_are_united() {
    for way in [Way::Backup, Way::Code] {
        payments_from_two_devices_are_united_by(way);
    }
}

fn payments_from_two_devices_are_united_by(way: Way) {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let invoice = issue(&mut laptop, &start, &draft, 2_000);
    let mut phone = laptop.clone();
    let half = |date| Payment {
        date,
        amount: 50_000,
    };
    phone.update(
        &invoice
            .add_payment(half(day(11, 10)), at(3_000))
            .expect("оплата"),
    );
    laptop.update(
        &invoice
            .add_payment(half(day(11, 12)), at(4_000))
            .expect("оплата"),
    );

    exchange_by(way, &mut laptop, &mut phone);

    assert_eq!(laptop, phone, "базы разошлись");
    let merged: Document = laptop.get(invoice.id());
    assert_eq!(merged.payments(), [half(day(11, 10)), half(day(11, 12))]);
    assert_eq!(merged.left(), Ok(Money::new(0, Currency::Amd)));

    // Телефон убирает оплату 10.11 — после обмена её нет и на ноутбуке.
    let known: Document = phone.get(invoice.id());
    phone.update(
        &known
            .remove_payment(half(day(11, 10)), at(5_000))
            .expect("убрана"),
    );
    exchange_by(way, &mut phone, &mut laptop);
    assert_eq!(laptop, phone, "базы разошлись после уборки");
    let merged: Document = laptop.get(invoice.id());
    assert_eq!(merged.payments(), [half(day(11, 12))], "убранная вернулась");

    // «Вернуть» на ноутбуке — та же отметка: после обмена она есть у обоих.
    let back = merged
        .add_payment(half(day(11, 10)), at(6_000))
        .expect("возвращена");
    assert_eq!(back.received().len(), 2, "«Вернуть» завело вторую отметку");
    laptop.update(&back);
    exchange_by(way, &mut laptop, &mut phone);
    assert_eq!(laptop, phone);
    let merged: Document = phone.get(invoice.id());
    assert_eq!(merged.payments(), [half(day(11, 10)), half(day(11, 12))]);
}

/// Оплаты версий до 33 — без момента: одна сторона без такой оплаты могла её
/// и стереть, и не видеть. Правило для них прежнее: остаётся, если её
/// список правили не раньше, — как до задачи 174. Оплата с моментом
/// остаётся всегда.
#[test]
fn legacy_payments_merge_by_the_old_rule() {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let invoice = issue(&mut laptop, &start, &draft, 2_000);
    // Оплата версии 32: без идентификатора и момента — правка записью целиком.
    let paid = invoice
        .add_payment(
            Payment {
                date: day(11, 10),
                amount: 100_000,
            },
            at(3_000),
        )
        .expect("оплата");
    let legacy = encode(&paid)
        .replace(&format!(r#","id":"{}""#, paid.received()[0].id), "")
        .replace(r#","changed":3000"#, "");
    let legacy: Document = decode(&legacy).expect("оплата без момента читается");
    assert!(legacy.received()[0].changed.is_none());
    let mut phone = laptop.clone();
    phone.insert(&legacy);
    // Ноутбук правил список позже — убрал её ещё версией 32 (стёр).
    let cleared = encode(&legacy)
        .replace(r#""modified":3000"#, r#""modified":4000"#)
        .replace(
            &format!(
                r#"{{"date":"2026-11-10","amount":100000,"id":"{}"}}"#,
                legacy.received()[0].id
            ),
            "",
        );
    let cleared: Document = decode(&cleared).expect("пустой список читается");
    assert!(cleared.received().is_empty());
    laptop.insert(&cleared);
    exchange(&mut laptop, &mut phone);
    assert_eq!(laptop, phone, "базы разошлись");
    let merged: Document = laptop.get(invoice.id());
    assert!(
        merged.payments().is_empty(),
        "стёртая оплата версии 32 вернулась"
    );
}

/// Часы ноутбука спешат на час (п. 4 списка тестировщика, не дефект):
/// ноутбук правит запись, телефон с верными часами получает её и правит то же
/// поле — после обмена остаётся правка телефона: момент правки только растёт
/// (`RecordMeta::touch`), и правка после обмена позже полученной.
#[test]
fn an_edit_after_an_exchange_wins_over_a_fast_clock() {
    let start = start();
    let hour = 3_600_000;
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let mut phone = laptop.clone();
    let ahead = draft
        .edit(invoice_data(&start.client, 150_000), at(2_000 + hour))
        .expect("правится")
        .expect("изменён");
    laptop.update(&ahead);
    phone.restore(&laptop.backup());
    let received: Document = phone.get(draft.id());
    let own = received
        .edit(invoice_data(&start.client, 170_000), at(10_000))
        .expect("правится")
        .expect("изменён");
    assert!(
        own.meta().modified() > ahead.meta().modified(),
        "момент правки не вырос"
    );
    phone.update(&own);
    exchange(&mut phone, &mut laptop);
    assert_eq!(laptop, phone, "базы разошлись");
    let merged: Document = laptop.get(draft.id());
    assert_eq!(
        merged.total(),
        Ok(Money::new(170_000, Currency::Amd)),
        "правка телефона пропала"
    );
}

/// Выпуск, уже лёгший развилкой, правят на третьем устройстве, которое
/// развилки ещё не видело (оплата 100 000 ֏ на `c` — копии ноутбука до
/// обмена): после обменов он остаётся одним документом с оплатой, а не
/// возвращается под идентификатор черновика вторым. Поэтому под
/// идентификатором — выпуск по отпечатку, а не поздний (`issues`).
#[test]
fn an_issue_already_forked_does_not_come_back_twice() {
    for way in [Way::Backup, Way::Code] {
        an_issue_already_forked_does_not_come_back_twice_by(way);
    }
}

fn an_issue_already_forked_does_not_come_back_twice_by(way: Way) {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let mut phone = laptop.clone();
    let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
    let mut third = laptop.clone();
    let edited = draft
        .edit(invoice_data(&start.client, 200_000), at(2_500))
        .expect("правится")
        .expect("изменён");
    phone.update(&edited);
    issue(&mut phone, &start, &edited, 3_000);
    exchange_by(way, &mut laptop, &mut phone);
    let own: Document = third.get(draft.id());
    assert_eq!(
        own.issued(),
        laptop_issue.issued(),
        "у третьего — выпуск ноутбука"
    );
    third.update(
        &own.add_payment(
            Payment {
                date: day(11, 20),
                amount: 100_000,
            },
            at(9_000),
        )
        .expect("оплата"),
    );
    exchange_by(way, &mut third, &mut phone);
    exchange_by(way, &mut phone, &mut laptop);
    exchange_by(way, &mut laptop, &mut third);
    assert_eq!(laptop, phone, "ноутбук и телефон разошлись");
    assert_eq!(phone, third, "телефон и третий разошлись");
    let documents: Vec<Document> = laptop.all();
    assert_eq!(totals(&documents), [100_000, 200_000], "выпуск стал двумя");
    let paid = documents
        .iter()
        .find(|document| document.total().ok() == Some(Money::new(100_000, Currency::Amd)))
        .expect("выпуск ноутбука");
    assert_eq!(paid.payments().len(), 1, "оплата третьего пропала");
}

/// Акт по счёту `invoice` на сумму `amount` — выпущенный на устройстве `base`;
/// он помнит выпуск счёта (`basis_issue`, задача 177).
fn act(base: &mut Base, start: &Start, invoice: &Document, amount: i64, now: i64) -> Document {
    act_by(base, start, invoice, amount, now, true)
}

/// Акт по счёту — и, когда `printed` ложно, без выпуска основания, каким его
/// делали версии до 0.0.294 (формат 34 и раньше): такой слияние относит по
/// присутствию.
fn act_by(
    base: &mut Base,
    start: &Start,
    invoice: &Document,
    amount: i64,
    now: i64,
    printed: bool,
) -> Document {
    let mut data = invoice.act_data(day(11, 25)).expect("акт по счёту");
    if !printed {
        data.basis_issue = None;
    }
    data.items = vec![Item {
        text: line("Этап"),
        quantity_e3: 1_000,
        price: amount,
    }];
    let draft = Document::create(data, at(now)).expect("черновик акта");
    base.insert(&draft);
    issue(base, start, &draft, now + 1)
}

/// Случай п. 5 (задача 174): счёт 100 000 ֏, ноутбук выпустил акт на
/// 70 000, телефон — на 60 000, и каждый прошёл проверку «не больше счёта»
/// у себя. После обмена оба акта целы — доход 130 000 ֏, — а счёт с актами
/// больше суммы назван (`Document::over_acted`): окно говорит это и там, где
/// виден доход.
#[test]
fn acts_over_their_invoice_after_a_merge_are_named() {
    for way in [Way::Backup, Way::Code] {
        acts_over_their_invoice_after_a_merge_are_named_by(way);
    }
}

fn acts_over_their_invoice_after_a_merge_are_named_by(way: Way) {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let invoice = issue(&mut laptop, &start, &draft, 2_000);
    let mut phone = laptop.clone();
    act(&mut laptop, &start, &invoice, 70_000, 3_000);
    act(&mut phone, &start, &invoice, 60_000, 4_000);

    exchange_by(way, &mut laptop, &mut phone);

    assert_eq!(laptop, phone, "базы разошлись");
    let documents: Vec<Document> = laptop.all();
    let merged: Document = laptop.get(invoice.id());
    assert_eq!(merged.acts(&documents).count(), 2, "акт пропал");
    let over = Document::over_acted(&documents);
    assert_eq!(over.len(), 1, "счёт с актами больше суммы не назван");
    assert_eq!(over[0].0.id(), invoice.id());
    assert_eq!(over[0].1, Money::new(30_000, Currency::Amd));
}

/// Один черновик выпустили оба устройства — ноутбук на 100 000 ֏, телефон,
/// поправив, на 200 000 ֏, — и каждый сделал акт по своему выпуску: ноутбук
/// на 60 000, телефон на 150 000. Ноутбук, телефон, черновик, акты ноутбука
/// и телефона.
struct ActsOfTwins {
    laptop: Base,
    phone: Base,
    draft: RecordId,
    laptop_act: RecordId,
    phone_act: RecordId,
}

fn acts_of_twins(printed: bool) -> ActsOfTwins {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let mut phone = laptop.clone();
    let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
    let laptop_act = act_by(&mut laptop, &start, &laptop_issue, 60_000, 3_000, printed).id();
    let edited = draft
        .edit(invoice_data(&start.client, 200_000), at(4_000))
        .expect("правится")
        .expect("изменён");
    phone.update(&edited);
    let phone_issue = issue(&mut phone, &start, &edited, 5_000);
    let phone_act = act_by(&mut phone, &start, &phone_issue, 150_000, 6_000, printed).id();
    ActsOfTwins {
        laptop,
        phone,
        draft: draft.id(),
        laptop_act,
        phone_act,
    }
}

/// Выпуск на `amount` среди документов базы.
fn issue_of(documents: &[Document], amount: i64) -> &Document {
    documents
        .iter()
        .find(|document| {
            document.data().kind == DocKind::Invoice
                && document.total().ok() == Some(Money::new(amount, Currency::Amd))
        })
        .expect("выпуск")
}

/// Акт, пришедший только со стороны выпуска, лёгшего развилкой, — по
/// развилке (решение человека 2026-12-15 к задаче 174): после обмена в обе
/// стороны — копией и кодом, кто бы ни начал, — у каждого выпуска свой акт,
/// доход по актам верен, счёта с актами больше суммы нет, обе базы — одни
/// и те же строки, а повтор слияния ничего не пишет. До этой версии оба акта
/// оставались на черновике, и выпуск под ним получал оба: 60 000 и 150 000
/// на счёт в 100 000 или 200 000. Чей выпуск ляжет развилкой, решают
/// случайные идентификаторы, — поэтому по восемь раз: первым сливает то
/// устройство, чей выпуск проиграл, и то, чей выиграл. И так — и у актов,
/// которые помнят свой выпуск (с 0.0.294, задача 177), и у актов прежних
/// версий без него.
#[test]
fn acts_of_the_forked_issue_follow_it() {
    let mut wrong = Vec::new();
    for (way, laptop_first, printed) in (0..8).flat_map(|_| {
        [Way::Backup, Way::Code].into_iter().flat_map(|way| {
            [
                (way, true, true),
                (way, false, true),
                (way, true, false),
                (way, false, false),
            ]
        })
    }) {
        let ActsOfTwins {
            mut laptop,
            mut phone,
            draft,
            laptop_act,
            phone_act,
        } = acts_of_twins(printed);
        if laptop_first {
            exchange_by(way, &mut laptop, &mut phone);
        } else {
            exchange_by(way, &mut phone, &mut laptop);
        }
        let case =
            format!("{way:?}, ноутбук первым — {laptop_first}, акт помнит выпуск — {printed}");
        if laptop != phone {
            wrong.push(format!("{case}: базы разошлись"));
            continue;
        }
        let documents: Vec<Document> = laptop.all();
        let (hundred, two_hundred) = (issue_of(&documents, 100_000), issue_of(&documents, 200_000));
        let basis_of = |id: RecordId| documents.iter().find(|d| d.id() == id)?.data().basis;
        if basis_of(laptop_act) != Some(hundred.id()) {
            wrong.push(format!("{case}: акт ноутбука — не по его выпуску"));
        }
        if basis_of(phone_act) != Some(two_hundred.id()) {
            wrong.push(format!("{case}: акт телефона — не по его выпуску"));
        }
        let acted = |invoice: &Document| invoice.acted(&documents).map(|money| money.minor());
        if (acted(hundred), acted(two_hundred)) != (Ok(60_000), Ok(150_000)) {
            wrong.push(format!(
                "{case}: доход по актам {:?}, {:?}",
                acted(hundred),
                acted(two_hundred)
            ));
        }
        if !Document::over_acted(&documents).is_empty() {
            wrong.push(format!("{case}: счёт с актами больше суммы"));
        }
        // Под черновиком — один из выпусков, развилка — другой.
        if ![hundred.id(), two_hundred.id()].contains(&draft) {
            wrong.push(format!("{case}: под черновиком не выпуск"));
        }
        let again = laptop.clone();
        if phone.restore(&again.backup()) != 0 || laptop != phone {
            wrong.push(format!("{case}: повтор что-то записал"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Акт прежней версии (без выпуска основания), который уже был на обоих
/// устройствах, когда выпуск лёг развилкой, — не трогается: он пришёл на
/// телефон кодом с изменениями с дня без своего счёта и связан там
/// с выпуском телефона, и по какому выпуску он сделан, слиянию не узнать.
/// Его называет карточка (`Key::DocBasisTwice`), а базы после обмена — одни
/// и те же строки. Акт, который помнит свой выпуск, — следующий тест.
#[test]
fn an_act_on_both_sides_stays_on_the_draft() {
    an_act_on_both_sides(false);
}

/// Акт, который помнит свой выпуск (задача 177), и с обеих сторон —
/// у выпуска, по которому его сделали: у выпуска ноутбука на 100 000 ֏, лёг
/// ли тот под черновиком или развилкой, кто бы ни начал обмен. Чей выпуск
/// ляжет развилкой, решают случайные идентификаторы, — поэтому по восемь раз.
#[test]
fn an_act_on_both_sides_follows_its_issue() {
    for _ in 0..8 {
        an_act_on_both_sides(true);
    }
}

fn an_act_on_both_sides(printed: bool) {
    let mut wrong = Vec::new();
    for laptop_first in [true, false] {
        let start = start();
        let draft =
            Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
        let mut laptop = start.base.clone();
        laptop.insert(&draft);
        let mut phone = laptop.clone();
        let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
        let edited = draft
            .edit(invoice_data(&start.client, 200_000), at(2_500))
            .expect("правится")
            .expect("изменён");
        phone.update(&edited);
        issue(&mut phone, &start, &edited, 2_600);
        let laptop_act = act_by(&mut laptop, &start, &laptop_issue, 60_000, 3_000, printed).id();
        // Код ноутбука с изменениями с момента после выпуска: акт без счёта.
        laptop.code_since_to(&mut phone, at(2_800));
        let carried: Document = phone.get(laptop_act);
        assert_eq!(
            carried.data().basis,
            Some(draft.id()),
            "акт не пришёл кодом"
        );
        if laptop_first {
            exchange(&mut laptop, &mut phone);
        } else {
            exchange(&mut phone, &mut laptop);
        }
        if laptop != phone {
            wrong.push(format!("ноутбук первым — {laptop_first}: базы разошлись"));
            continue;
        }
        let act: Document = laptop.get(laptop_act);
        let documents: Vec<Document> = laptop.all();
        let own = issue_of(&documents, 100_000).id();
        if !printed && act.data().basis != Some(draft.id()) {
            wrong.push(format!(
                "ноутбук первым — {laptop_first}: акт с обеих сторон перенесён"
            ));
        }
        if printed && act.data().basis != Some(own) {
            wrong.push(format!(
                "ноутбук первым — {laptop_first}: акт не у выпуска, по которому сделан"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Со стороны базы акт прежней версии (без выпуска основания) переносит
/// только копия всех записей ([`Scope::Whole`]): код с изменениями с дня
/// ([`Scope::Part`]) мог не нести акт, пришедший в базу с того же устройства
/// раньше. Устройство, чей выпуск ложится развилкой, получает выпуск другого
/// кодом с дня — его акт остаётся на черновике; копией — переходит на
/// развилку. Акт, который помнит свой выпуск, переходит и кодом — следующий
/// тест.
#[test]
fn only_a_whole_copy_moves_the_act_of_the_base() {
    let ActsOfTwins {
        laptop,
        phone,
        draft,
        laptop_act,
        phone_act,
    } = acts_of_twins(false);
    // Чей выпуск ляжет развилкой: с большим отпечатком.
    let print = |base: &Base| -> [u8; 32] {
        let issued: Document = base.get(draft);
        issued.issue_print().expect("выпущен")
    };
    let (mut loser, winner, loser_act) = if print(&laptop) > print(&phone) {
        (laptop, phone, laptop_act)
    } else {
        (phone, laptop, phone_act)
    };
    let mut by_code = loser.clone();
    winner.code_since_to(&mut by_code, at(1_500));
    let kept: Document = by_code.get(loser_act);
    assert_eq!(kept.data().basis, Some(draft), "код с дня перенёс акт базы");
    loser.restore(&winner.backup());
    let moved: Document = loser.get(loser_act);
    let fork = moved.data().basis.expect("основание");
    assert_ne!(fork, draft, "копия всех записей не перенесла акт базы");
    let forked: Document = loser.get(fork);
    assert_eq!(forked.twin(), Some(draft));
}

/// Акт базы, который помнит свой выпуск (задача 177), переходит на развилку
/// и кодом с изменениями с дня: какой выпуск, записано в самом акте, и
/// присутствие на другой стороне не нужно.
#[test]
fn a_code_of_a_day_moves_a_printed_act_of_the_base() {
    let ActsOfTwins {
        laptop,
        phone,
        draft,
        laptop_act,
        phone_act,
    } = acts_of_twins(true);
    let print = |base: &Base| -> [u8; 32] {
        let issued: Document = base.get(draft);
        issued.issue_print().expect("выпущен")
    };
    let (mut loser, winner, loser_act) = if print(&laptop) > print(&phone) {
        (laptop, phone, laptop_act)
    } else {
        (phone, laptop, phone_act)
    };
    winner.code_since_to(&mut loser, at(1_500));
    let moved: Document = loser.get(loser_act);
    let fork = moved.data().basis.expect("основание");
    assert_ne!(
        fork, draft,
        "код с дня не перенёс акт, который помнит выпуск"
    );
    let forked: Document = loser.get(fork);
    assert_eq!(forked.twin(), Some(draft));
    assert_eq!(
        Some(forked.issue_print().expect("выпущен")),
        moved.data().basis_issue.map(|print| print.0),
        "акт — не у своего выпуска"
    );
}

/// Акт, который помнит свой выпуск (задача 177), пришёл кодом с дня без
/// своего счёта — с третьего устройства, где выпуск телефона ещё лежал под
/// черновиком, — уже после того, как два выпуска разошлись развилкой: он
/// встаёт к выпуску телефона, на развилку или под черновик, где тот лежит.
/// Прежнее правило «по присутствию» его не трогало: развилки в этом слиянии
/// не было (ревью reviewer-data 0.0.286). По восемь раз — чей выпуск ляжет
/// развилкой, решают случайные идентификаторы.
#[test]
fn an_act_without_its_invoice_finds_its_issue() {
    let mut wrong = Vec::new();
    for _ in 0..8 {
        let start = start();
        let draft =
            Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
        let mut laptop = start.base.clone();
        laptop.insert(&draft);
        let mut phone = laptop.clone();
        issue(&mut laptop, &start, &draft, 2_000);
        let edited = draft
            .edit(invoice_data(&start.client, 200_000), at(2_500))
            .expect("правится")
            .expect("изменён");
        phone.update(&edited);
        let phone_issue = issue(&mut phone, &start, &edited, 2_600);
        let mut third = phone.clone();
        exchange(&mut laptop, &mut phone);
        let late = act(&mut third, &start, &phone_issue, 150_000, 3_000).id();
        third.code_since_to(&mut laptop, at(2_800));
        let documents: Vec<Document> = laptop.all();
        let own = issue_of(&documents, 200_000).id();
        let landed: Document = laptop.get(late);
        if landed.data().basis != Some(own) {
            wrong.push(format!(
                "акт третьего — у {:?}, а выпуск телефона — {own:?}",
                landed.data().basis
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Черновик акта, выпущенный на двух устройствах (ревью reviewer-data
/// 0.0.294): счёт выпущен дважды, акт по выпуску ноутбука ушёл кодом
/// черновиком на телефон, и оба его выпустили. После обмена в обе стороны —
/// копией и кодом, кто бы ни начал, и ещё раз — два выпуска акта, а не три,
/// оба у выпуска счёта ноутбука, и базы одни и те же строки. Перенос акта
/// не должен менять отпечаток, по которому слияние решает, какой выпуск акта
/// остаётся под черновиком: иначе устройства решают по разным парам.
/// По восемь раз — отпечатки зависят от случайных идентификаторов.
#[test]
fn an_act_issued_on_two_devices_stays_two_acts() {
    let mut wrong = Vec::new();
    for (way, laptop_first) in (0..8).flat_map(|_| {
        [Way::Backup, Way::Code]
            .into_iter()
            .flat_map(|way| [(way, true), (way, false)])
    }) {
        let start = start();
        let draft =
            Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
        let mut laptop = start.base.clone();
        laptop.insert(&draft);
        let mut phone = laptop.clone();
        let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
        let edited = draft
            .edit(invoice_data(&start.client, 200_000), at(2_500))
            .expect("правится")
            .expect("изменён");
        phone.update(&edited);
        let phone_issue = issue(&mut phone, &start, &edited, 2_600);
        let mut data = laptop_issue.act_data(day(11, 25)).expect("акт по счёту");
        data.items = vec![Item {
            text: line("Этап"),
            quantity_e3: 1_000,
            price: 50_000,
        }];
        let act_draft = Document::create(data, at(3_000)).expect("черновик акта");
        laptop.insert(&act_draft);
        laptop.code_since_to(&mut phone, at(2_900));
        issue(&mut laptop, &start, &act_draft, 3_100);
        // У телефона до него — свой акт: номер выпуска X там другой.
        act(&mut phone, &start, &phone_issue, 10_000, 3_200);
        issue(&mut phone, &start, &act_draft, 3_300);
        let case = format!("{way:?}, ноутбук первым — {laptop_first}");
        let x = act_draft.id();
        let mut check = |base: &Base, when: &str| {
            let documents: Vec<Document> = base.all();
            let acts: Vec<&Document> = documents
                .iter()
                .filter(|document| document.id() == x || document.twin() == Some(x))
                .collect();
            let own = issue_of(&documents, 100_000).id();
            if acts.len() != 2 {
                wrong.push(format!("{case}, {when}: актов {}, а не два", acts.len()));
            }
            if acts.iter().any(|act| act.data().basis != Some(own)) {
                wrong.push(format!("{case}, {when}: акт не у выпуска ноутбука"));
            }
        };
        // В одну сторону — уже на своём выпуске: и развилка акта, которую
        // уложило это слияние (находка 2б того же ревью).
        let (from, to) = if laptop_first {
            (&laptop, &phone)
        } else {
            (&phone, &laptop)
        };
        let mut receiver = to.clone();
        send_by(way, from, &mut receiver);
        check(&receiver, "в одну сторону");
        for _ in 0..2 {
            if laptop_first {
                exchange_by(way, &mut laptop, &mut phone);
            } else {
                exchange_by(way, &mut phone, &mut laptop);
            }
        }
        if laptop != phone {
            wrong.push(format!("{case}: базы разошлись"));
            continue;
        }
        check(&laptop, "после обменов");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Итог восстановления называет каждую запись копии один раз (ревью refuter
/// 0.0.294; двойной счёт — с 0.0.285): выпуск копии, лёгший развилкой, —
/// «новый», а не ещё и «уже был здесь», и запись книги, из которой слияние
/// убрало файл, убранный в копии, — «заменена», а не ещё и «уже была здесь».
/// Окно говорит «Уже было здесь, без изменений: N» этим числом.
#[test]
fn every_record_of_a_copy_is_counted_once() {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let mut phone = laptop.clone();
    let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
    let edited = draft
        .edit(invoice_data(&start.client, 200_000), at(2_500))
        .expect("правится")
        .expect("изменён");
    phone.update(&edited);
    let phone_issue = issue(&mut phone, &start, &edited, 2_600);
    let (loser, winner) = if laptop_issue.issue_print() > phone_issue.issue_print() {
        (laptop, phone)
    } else {
        (phone, laptop)
    };
    let (added, updated, unchanged, sent) = winner.counts(&loser.backup());
    assert_eq!(
        (added, updated, unchanged),
        (1, 0, sent - 1),
        "выпуск копии лёг развилкой: новых {added}, заменённых {updated}, \
         без изменений {unchanged} из {sent}"
    );

    let operation = Operation::create(expense("Хостинг"), at(1_000)).expect("годна");
    let mut base = start.base.clone();
    base.insert(&operation);
    attach(&mut base, operation.id(), "чек.pdf", 1_500);
    // Метка «убран» пришла сюда раньше записи книги, которая файл ещё
    // называет: так копия несёт и то, и другое.
    let mut other = base.clone();
    let listed: Operation = other.get(operation.id());
    let file: Attachment = other.get(listed.data().attachments[0].id);
    other.update(&file.remove(at(2_000)).expect("убран"));
    let copy = other.backup();
    let (added, updated, unchanged, sent) = base.counts(&copy);
    assert_eq!(
        (added, updated, unchanged),
        (0, 2, sent - 2),
        "файл убран из записи книги: новых {added}, заменённых {updated}, \
         без изменений {unchanged} из {sent}"
    );
    base.restore(&copy);
    let pruned: Operation = base.get(operation.id());
    assert!(
        pruned.data().attachments.is_empty(),
        "убранный файл остался в записи"
    );

    // Акт, выпущенный на обоих устройствах: выпуск счёта и выпуск акта копии
    // ложатся развилками, а акт базы переносится на развилку счёта — две
    // «новых», одна «заменена», а «без изменений» — только клиент. Чей
    // выпуск проигрывает, решают случайные идентификаторы: ждём случая, где
    // проигрывают оба выпуска копии.
    for _ in 0..400 {
        let start = self::start();
        let draft =
            Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
        let mut laptop = start.base.clone();
        laptop.insert(&draft);
        let mut phone = laptop.clone();
        let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
        let edited = draft
            .edit(invoice_data(&start.client, 200_000), at(2_500))
            .expect("правится")
            .expect("изменён");
        phone.update(&edited);
        let phone_issue = issue(&mut phone, &start, &edited, 2_600);
        if laptop_issue.issue_print() < phone_issue.issue_print() {
            continue;
        }
        let act_draft = Document::create(
            laptop_issue.act_data(day(11, 25)).expect("акт по счёту"),
            at(3_000),
        )
        .expect("черновик акта");
        let mut sent_phone = phone.clone();
        sent_phone.insert(&act_draft);
        let laptop_act = {
            laptop.insert(&act_draft);
            issue(&mut laptop, &start, &act_draft, 3_100)
        };
        // Номер акта на телефоне — другой: до него там свой акт.
        act(&mut sent_phone, &start, &phone_issue, 10_000, 3_200);
        let phone_act = act_draft
            .issue(
                &sent_phone.all(),
                0,
                Some(&start.profile),
                Some(None),
                &start.client,
                at(3_300),
            )
            .expect("выпущен");
        if laptop_act.issue_print() == phone_act.issue_print()
            || laptop_act.issue_print() < phone_act.issue_print()
        {
            continue;
        }
        sent_phone.update(&phone_act);
        let (added, updated, unchanged, sent) = sent_phone.counts(&laptop.backup());
        assert_eq!(
            (added, updated, unchanged),
            (2, 1, sent - 2),
            "выпуски копии — развилками, акт базы перенесён: новых {added}, \
             заменённых {updated}, без изменений {unchanged} из {sent}"
        );
        return;
    }
    panic!("за 400 попыток не вышло, чтобы проиграли оба выпуска копии");
}

/// Акт, который помнит свой выпуск (задача 177), прежнее правило «по
/// присутствию» не трогает: акт по выпуску-победителю, сделанный на третьем
/// устройстве и пришедший к проигравшему кодом без счёта, — со стороны,
/// чей выпуск ложится развилкой, — остаётся под черновиком, у своего
/// выпуска, и когда проигравший шлёт копию победителю (акт копии, которого
/// нет в базе), и когда победитель шлёт её проигравшему (акт базы, которого
/// нет в копии). По «присутствию» он ушёл бы на развилку чужого выпуска,
/// а `place_acts` его уже не вернул бы.
#[test]
fn a_printed_act_is_not_moved_by_presence() {
    let mut wrong = Vec::new();
    for way in [Way::Backup, Way::Code] {
        for loser_sends in [true, false] {
            let start = start();
            let draft = Document::create(invoice_data(&start.client, 100_000), at(1_000))
                .expect("черновик");
            let mut laptop = start.base.clone();
            laptop.insert(&draft);
            let mut phone = laptop.clone();
            let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
            let edited = draft
                .edit(invoice_data(&start.client, 200_000), at(2_500))
                .expect("правится")
                .expect("изменён");
            phone.update(&edited);
            let phone_issue = issue(&mut phone, &start, &edited, 2_600);
            let (mut loser, mut winner, winner_issue) =
                if laptop_issue.issue_print() > phone_issue.issue_print() {
                    (laptop, phone, phone_issue)
                } else {
                    (phone, laptop, laptop_issue)
                };
            let mut third = winner.clone();
            let y = act(&mut third, &start, &winner_issue, 50_000, 3_000).id();
            third.code_since_to(&mut loser, at(2_900));
            let (from, to) = if loser_sends {
                (&loser, &mut winner)
            } else {
                (&winner, &mut loser)
            };
            send_by(way, from, to);
            let landed: Document = to.get(y);
            if landed.data().basis != Some(draft.id()) {
                wrong.push(format!(
                    "{way:?}, шлёт проигравший — {loser_sends}: акт победителя ушёл на {:?}",
                    landed.data().basis
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Развилка счёта, пришедшая готовой записью — кодом с устройства, которое
/// сделало её само, — забирает акт базы, сделанный по ней, хотя двух
/// выпусков в этом слиянии не было (ревью reviewer-data 0.0.294, находка 2а).
/// Третье устройство знает только выпуск-победитель, акт по проигравшему
/// пришёл к нему кодом без счёта и остался под черновиком; потом победитель
/// узнал проигравший выпуск и прислал одну развилку. Итог восстановления не
/// считает перенесённый акт дважды — и «заменён», и «уже был здесь» (там же,
/// находка 3).
#[test]
fn a_fork_that_came_as_a_record_takes_its_acts() {
    let start = start();
    let draft =
        Document::create(invoice_data(&start.client, 100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let mut phone = laptop.clone();
    let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
    let edited = draft
        .edit(invoice_data(&start.client, 200_000), at(2_500))
        .expect("правится")
        .expect("изменён");
    phone.update(&edited);
    let phone_issue = issue(&mut phone, &start, &edited, 2_600);
    let (mut loser, mut winner, loser_issue) =
        if laptop_issue.issue_print() > phone_issue.issue_print() {
            (laptop, phone, laptop_issue)
        } else {
            (phone, laptop, phone_issue)
        };
    let x = act(&mut loser, &start, &loser_issue, 50_000, 3_000).id();
    let mut third = start.base.clone();
    winner.code_to(&mut third);
    loser.code_since_to(&mut third, at(2_900));
    let waiting: Document = third.get(x);
    assert_eq!(
        waiting.data().basis,
        Some(draft.id()),
        "развилки ещё нет — акт под черновиком"
    );
    assert!(
        !waiting.basis_known(&third.all::<Document>()),
        "под черновиком другой выпуск, а карточка молчит"
    );
    // Счёт: акт третьего пришёл к проигравшему копией без изменений и там
    // переносится — один раз «заменён», а не ещё и «уже был здесь».
    let file = third.backup();
    let (added, updated, unchanged, sent) = loser.counts(&file);
    assert_eq!(
        added + updated + unchanged,
        sent + 1,
        "записи копии посчитаны не по разу: новых {added}, заменённых {updated}, \
         без изменений {unchanged} из {sent} и развилка"
    );
    let file = loser.backup();
    winner.restore(&file);
    let fork = Document::twin_id(draft.id(), &loser_issue.issue_print().expect("выпущен"));
    winner.code_only_to(&mut third, |kind, id| {
        kind == Document::KIND && id == fork.to_string()
    });
    let moved: Document = third.get(x);
    assert_eq!(
        moved.data().basis,
        Some(fork),
        "развилка пришла записью, а акт остался под черновиком"
    );
    assert!(
        moved.basis_known(&third.all::<Document>()),
        "акт на своём выпуске, а карточка предупреждает"
    );
}

/// Перенос акта на развилку перебивает только то, что было до него (ревью
/// reviewer-data 0.0.286): курс акта, поставленный на третьем устройстве
/// после прежней правки поля, не пропадает, хотя устройство стороны развилки
/// подписало акт ещё позже — момент записи у него позже курса. Основание —
/// своё поле слияния (`fields::APART`, формат 34): перенос не спорит с курсом,
/// и после обмена целы и перенос, и курс, и подпись.
#[test]
fn a_rate_set_elsewhere_survives_the_rebase() {
    let start = start();
    let usd = |amount| DocumentData {
        currency: Currency::Usd,
        ..invoice_data(&start.client, amount)
    };
    let draft = Document::create(usd(100_000), at(1_000)).expect("черновик");
    let mut laptop = start.base.clone();
    laptop.insert(&draft);
    let mut phone = laptop.clone();
    let laptop_issue = issue(&mut laptop, &start, &draft, 2_000);
    let edited = draft
        .edit(usd(200_000), at(2_500))
        .expect("правится")
        .expect("изменён");
    phone.update(&edited);
    let phone_issue = issue(&mut phone, &start, &edited, 2_600);
    let (mut loser, mut winner, loser_issue) =
        if laptop_issue.issue_print() > phone_issue.issue_print() {
            (laptop, phone, laptop_issue)
        } else {
            (phone, laptop, phone_issue)
        };
    let x = act(&mut loser, &start, &loser_issue, 50_000, 3_000).id();
    let mut third = loser.clone();
    let rated = third
        .get::<Document>(x)
        .set_rate(Some(3_900_000), at(4_000))
        .expect("курс ставится")
        .expect("курс поставлен");
    third.update(&rated);
    let signed = loser
        .get::<Document>(x)
        .sign(day(11, 26), at(5_000))
        .expect("подписывается")
        .expect("подписан");
    loser.update(&signed);

    winner.restore(&loser.backup());
    let moved: Document = winner.get(x);
    assert_ne!(moved.data().basis, Some(draft.id()), "акт не перенесён");
    winner.restore(&third.backup());
    let merged: Document = winner.get(x);
    assert_eq!(
        merged.data().rate.map(|rate| rate.per_unit_e4()),
        Some(3_900_000),
        "курс третьего устройства пропал"
    );
    assert_eq!(merged.signed(), Some(day(11, 26)), "подпись пропала");
    assert_eq!(
        merged.data().basis,
        moved.data().basis,
        "курс отменил перенос"
    );
}

/// Порядок зависит от случайных идентификаторов файлов, и расхождение
/// прежних правил ловилось примерно в половине прогонов: по 16 раз с новыми
/// идентификаторами — оба сценария обоих проходов ревью, обоими путями.
#[test]
fn files_removed_and_added_at_once_keep_one_order() {
    for way in [Way::Backup, Way::Code] {
        for phone_adds in [false, true] {
            for _ in 0..16 {
                files_removed_and_added_at_once_keep_one_order_by(way, phone_adds);
            }
        }
    }
}

/// Телефон убирает файл (и, если `phone_adds`, прикладывает свой), а ноутбук
/// позже прикладывает новый к той же записи — между обменами (оба прохода ревью reviewer-data
/// задачи 174): после обмена в обе стороны, и кодом изменений с кодом файлов
/// тоже, строки записи одни и те же — тот же набор и тот же порядок, — без
/// убранного файла и с обоими новыми.
fn files_removed_and_added_at_once_keep_one_order_by(way: Way, phone_adds: bool) {
    let start = start();
    let operation = Operation::create(expense("Хостинг"), at(1_000)).expect("годна");
    let mut laptop = start.base.clone();
    laptop.insert(&operation);
    for (n, name) in ["первый.pdf", "второй.pdf"].iter().enumerate() {
        attach(&mut laptop, operation.id(), name, 2_000 + n as i64);
    }
    let mut phone = laptop.clone();
    let known: Operation = phone.get(operation.id());
    let mut data = known.data().clone();
    let first = data.attachments.remove(0).id;
    let saved = Operation::save(Some(&known), data, Vec::new(), at(3_000)).expect("сохранено");
    phone.update(&saved.operation.expect("запись изменилась"));
    let file: Attachment = phone.get(first);
    phone.update(&file.remove(at(3_000)).expect("убран"));
    if phone_adds {
        attach(&mut phone, operation.id(), "четвёртый.pdf", 3_500);
    }
    attach(&mut laptop, operation.id(), "третий.pdf", 4_000);

    exchange_by(way, &mut laptop, &mut phone);

    assert_eq!(laptop, phone, "{way:?}: базы разошлись");
    let merged: Operation = laptop.get(operation.id());
    let mut names: Vec<&str> = merged
        .data()
        .attachments
        .iter()
        .map(|file| file.name.as_str())
        .collect();
    names.sort_unstable();
    let wanted: &[&str] = if phone_adds {
        &["второй.pdf", "третий.pdf", "четвёртый.pdf"]
    } else {
        &["второй.pdf", "третий.pdf"]
    };
    assert_eq!(names, wanted, "{way:?}");
    // Повтор того же обмена ничего не меняет.
    let before = laptop.clone();
    exchange_by(way, &mut laptop, &mut phone);
    assert_eq!(laptop, before, "{way:?}: повтор обмена что-то поменял");
    assert_eq!(laptop, phone, "{way:?}: после повтора базы разошлись");
}
