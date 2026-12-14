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

    /// Записи слияния — в базу.
    fn land(&mut self, entries: &[Entry]) {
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
        to.land(read.entries());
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
        to.land(read.entries());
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

/// Акт по счёту `invoice` на сумму `amount` — выпущенный на устройстве `base`.
fn act(base: &mut Base, start: &Start, invoice: &Document, amount: i64, now: i64) -> Document {
    let mut data = invoice.act_data(day(11, 25)).expect("акт по счёту");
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
