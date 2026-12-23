# Kvartik Privacy and Personal Data Processing Policy

> Правка 2026-12-23 (задача 179, сессия 4; «да» человека 2026-12-23) — вместе
> с русским текстом: новый п. 6 — учётная запись
> покупателя, прежние п. 6 и 7 — 7 и 8; п. 5 — на кого чек и письма
> продавцу; «In short», п. 2 и 3 — в лад с этим.
>
> Правка 2026-12-15 — вместе с русским текстом: название с «обработкой
> персональных данных» и п. 5 — оплата картой, «когда она открыта на
> странице «Купить»»; «да» человека 2026-12-15.
>
> **Редакция от 24.12.2026** (задача 90, сессия 4): перевод «Коротко»,
> п. 2, 3, 5 и 6 и даты русского текста той же редакции; утвердил человек
> вместе с русским текстом 2026-12-04. Правка 2026-12-05 — вместе
> с русским текстом: «In short», п. 5 (что кабинет банка показывает
> продавцу, что сервер берёт из ответа банка) и VCR — Blob Solutions LLC
> с ՀՎՀՀ 02906081 (решения человека 2026-12-05 и 2026-12-06); «In short»
> и абзац п. 5 о данных карты — «да» человека 2026-12-06.
> Прежние редакции — от 22.11.2026
> ([privacy.2026-11-22.en.md](privacy.2026-11-22.en.md), на сайте —
> /en/privacy/2026-11-22/), от 21.11.2026
> ([privacy.2026-11-21.en.md](privacy.2026-11-21.en.md),
> /en/privacy/2026-11-21/), от 20.11.2026
> ([privacy.2026-11-20.en.md](privacy.2026-11-20.en.md),
> /en/privacy/2026-11-20/), от 18.11.2026
> ([privacy.2026-11-18.en.md](privacy.2026-11-18.en.md),
> /en/privacy/2026-11-18/) и от 09.11.2026
> ([privacy.2026-11-09.en.md](privacy.2026-11-09.en.md),
> /en/privacy/2026-11-09/), каждая по своему адресу.
>
> Перевод [privacy.ru.md](privacy.ru.md), утверждённого 2026-11-06. Блоки
> «Для проверки» — только в русском тексте. Квадратные скобки заполнены
> 2026-11-09 вместе с русским текстом.

**Edition of December 24, 2026.**

## In short

Your data from the app does not leave your device, except the questions
you ask the AI assistant if you connected your own AI provider's key to it:
the app sends them straight to that provider, not through us (section 2).
When you buy a key by card, the site keeps the order: the TIN, who the
receipt is for, the plan, the amount and the issued key. You enter your card
details on the bank's page, and the site does not receive them; what the
bank shows the seller about your payment is in section 5. A buyer account on
the site, when it is open there, is optional: for it the site keeps your
email address and a hash of your password, not the password itself
(section 6). The app has no accounts, and Kvartik has no analytics, no
counters and no ads anywhere.

## 1. Who is responsible

Kvartik is an app for individual entrepreneurs of Armenia at kvartik.com.
Individual entrepreneur Erik Cholakhyan (TIN (ՀՎՀՀ) 58111423, Yerevan) is responsible for it; the address for letters is cholakhyanerik@gmail.com.

## 2. Data in the app

The IE's details, clients, invoices and acts, income and expenses, files
attached to entries and the license key are kept only in the browser on your
device. The app sends them to no one, neither to us nor to third parties,
except what you ask the AI assistant yourself (below). This rests on more than a promise: the site's security
settings forbid the app to contact any address other than kvartik.com and
the four addresses at which the AI assistant asks AI providers.

If you keep payroll in the app, your employees' names, hiring and leaving
days, their social payment answer and salaries are kept there too — only in
the browser on your device and in your backups. The app sends them to no
one — neither to us nor to third parties — except what you ask the AI
assistant yourself. You enter this data as the employer and are responsible
for it: we do not receive it.

The app does not send the TIN from the profile to the server: the trial
is now a trial key from the seller (License Terms, section 3, and section 5
below). Until the edition of November 21, 2026 the Kvartik server checked
it, with your consent. That check is gone, and the server's records are
deleted. A version of the app that has not updated yet may, until it
updates, send the TIN to kvartik.com when it opens and when you return to
it, no more than once an hour; the site does not accept it and does not
keep it.

The AI assistant works only if you connected to it an API key of your own
account with one of the AI providers: Anthropic (Claude), OpenAI (ChatGPT),
Google (Gemini) or xAI (Grok). The key is kept only in the browser on this
device and does not go into backups. When you ask a question, the app sends
to that provider, straight from the browser and with your key: your
question, the earlier questions and answers of the same conversation,
today's date, the window language and Kvartik's reference — its tax rules
with their sources. None of this passes through the Kvartik server, and we
do not see it. The question carries no other data from the app — TIN, name,
clients, amounts, entries — unless you type it in yourself: the “Add my
details” button puts the regime, activity codes, registration day,
citizenship and residence status from the profile into the question field,
where you see them and can delete them before sending. The app does not keep
conversations: “New conversation” or a closed window erases them. The
provider also receives your IP address and browser details, processes the
question under its own terms and privacy policy, which you accepted when you
got the key, and charges you for the answers at its own prices. All four
providers are US companies (section 3). You can remove the key on the AI
assistant screen.

The app also keeps its settings on the device: the language, the day the
trial period started, the day of the last backup, a check value of the
backup password (not the password itself), the auto-backup folder and key if
you turned it on, the list of your IEs if there are several, which version
you have already seen, the AI assistant's key, provider and model if you
connected it, whether you opened the email to the seller about a trial key,
and other records about the window: its look, the language of the site's
pages, the term of the key, what has already been shown and done. What you
entered in the calculator on the site
also stays in your browser, so that the app can offer to take it into the
profile, and the “Buy” page remembers the key orders made or opened in this
browser (section 5). What the account pages remember in the browser is in section 6.
All of this is erased together with the site data in the browser settings.

## 3. What the hosting sees

The site runs on Cloudflare (Cloudflare, Inc., USA). When you open the
site, or the app checks for a new version, the browser, as with any site,
passes to Cloudflare your IP address and the technical details of the
request: which page or file it asks for and which browser you have. Your
data from the app is not in these requests (except the TIN in the question
of an earlier version of the app that has not updated yet, see section 2).
Calendar apps request the site
the same way if you subscribed to the deadlines calendar.

The site's server, which takes key orders, asks the bank about payment and
runs the buyer accounts, its database (what is in it, see sections 5 and 6)
and the service through which it sends emails (sections 5 and 6) also run on
Cloudflare. The server writes your IP address and browser details neither
into the order nor into the account. So that the database can be restored
after a failure, Cloudflare keeps its history for up to 30 days: for that
long, what has been deleted from the database can still be restored too.

Cloudflare keeps request records for 31 days, and the site owner can see
them in the Cloudflare dashboard, IP addresses included. We look at them
only to protect the site and to investigate failures, and we link them to
nothing and no one: we do not have your data from the app. Cloudflare also
processes these records under its own privacy policy. The USA is on the
list of countries with adequate protection of personal data kept by the
Personal Data Protection Agency of Armenia.

## 4. Backups and files

You make the backup yourself: it is a file encrypted with your password.
The password is stored nowhere and cannot be recovered. Where to put
a backup, a PDF or an export for your accountant, in email, a messenger or
a cloud, is your choice; the rules of those services apply there.

## 5. Buying a key and the trial key

A license key, bought or trial, is issued to the TIN (ՀՎՀՀ) of your IE or
organization and does not work with another TIN; only a trial “Pro” key for
an accountant may be issued by the seller without a TIN (License Terms,
section 3). A key can be bought by bank transfer to the seller's account
and, when card payment is open on the “Buy” page, by card; the seller
sends a trial key on request by email (License Terms, sections 2 and 3).

For a key bought by transfer and for a trial key the seller also needs a
name and a contact to send the key to. The seller receives the details of a
transfer from their bank.

For a card payment the site does not ask for a name, email or phone; an
email is needed only for the account, if you create one (section 6). The
order holds the TIN the key is issued to, who the receipt is for, the plan,
for “Pro” the number of entrepreneurs and, if you are renewing a key, your
current key. You decide who the receipt is for: an IE or an organization, in
which case you give the buyer's TIN, or a private individual. You pay on the
page of the seller's bank, IDBank (ԱյԴի Բանկ ՓԲԸ), through the ArCa payment gateway. You enter
your card details there: neither the site nor the seller receives the full
card number or the CVV code, and what the bank shows the seller about the
payment is described below. The site's server keeps in the orders database:

1. the order number and when the order was made and changed;
2. the TIN the key is issued to, the plan, the number of seats, the amount,
   the language of the payment page and the edition of the License Terms you
   accepted;
3. who the receipt is for: the buyer's TIN if the buyer is an IE or an
   organization — it may differ from the TIN the key is issued to — or that
   the buyer is a private individual;
4. the payment: which bank gateway it went through, its state and the
   bank's answers — the bank's order number, status and refusal codes, when
   the bank was asked and when it confirmed the payment;
5. the key you are renewing, if you entered it in the order;
6. the issued key: the day of issue, the last day and the key itself;
7. the receipt: its state, the sale number and the receipt link at VCR, how
   many times and when the receipt was sent, a technical key for resending
   it and, if the receipt was not issued, the reason in VCR's words;
8. if the order needed a person, why and when the seller was emailed about
   it (below).

The database holds no name, phone, IP address or card details; an email is
there only for the account, if you created one (section 6).

Who receives what for a card payment:

1. The server gives the seller's bank the order number, the amount, the
   plan with the number of seats, the payment page language and the address
   the bank returns you to after paying, without the TIN. The card you enter
   on the bank's page is processed by the bank and the payment systems under
   their own rules; the bank also sees your IP address and browser and does
   not ask for your email. In their account at the bank the seller sees,
   for each payment, its amount and time, the cardholder's name, your IP
   address and its country, the card number masked (only the first 6 and
   the last 4 digits), the card's expiry date, the payment system and the
   country of the bank that issued the card, and the 3-D Secure result.
   With them the seller finds your payment if you write without the order
   address. The site's server does not keep these details: from the bank's
   answer it takes only the order numbers, the status and refusal codes,
   the amount and the currency.
2. The receipt for a card payment is issued on the seller's behalf by the
   VCR electronic cash register (Blob Solutions LLC, TIN (ՀՎՀՀ) 02906081,
   Armenia, vcr.am): it receives the item's name and code, the number of
   seats, the price, the amount, that it was paid by card, the technical key
   for resending the receipt and who the buyer is: the TIN you gave for the
   receipt, which the law requires in a receipt for an IE or an
   organization, or, for a private individual, only that the buyer is one.
   For a refund it receives the same details for the refund receipt. The
   order number and the license key are not there. VCR passes the receipt to
   the tax authority, the SRC (ՊԵԿ), as the law requires, and keeps it under
   its own privacy policy.
3. The “Open the receipt” and “Receipt as PDF” links on the order page lead
   to the VCR site. The receipt page and the PDF are open to anyone who has
   the link, and they show the seller, the item, the amount and the buyer's
   TIN; a receipt for a private individual has no TIN. When you open them,
   you visit the VCR site, and it sees your IP address and browser under its
   own rules.
4. The server emails the seller when an order needs a person: the payment
   does not match, the bank has not answered, there is no key or no receipt.
   The email holds the first 8 characters of the order number, the day, the
   amount, what happened, the codes from the bank's answer, the sale number
   at VCR and VCR's words about the receipt, which may include the buyer's
   TIN. It goes through Cloudflare's email service and stays there and in the
   seller's mailbox; the seller keeps it no longer than the order itself.
5. The site's server, its database and the email service run on Cloudflare
   (section 3).

The address of the order page is the access to the key: anyone with it will
see the key, so do not send it to others. The “Buy” page remembers in your
browser up to the last 20 orders made or opened in it — number, TIN, plan
and number of seats — so that you can get back to the key without writing to the
seller.

The seller uses these data only to accept payment, to issue and renew the
key, to issue the receipt or the settlement document, to refund and to meet
tax obligations. The basis is the license contract (for a bought key, made
by paying; for a trial key, by the letter asking for it) and tax law. The
seller keeps an order paid by card and the purchase correspondence, by
transfer or by card, for five years after the end of the year of the sale,
and an order whose payment the bank never finally answered for five years
after the end of the year of the order; then they are deleted. An unpaid
order is deleted after 30 days, the data about a trial key three years after
its issue. The seller passes these data only to those named above and to the
tax authorities when the law requires it; letters to the seller go through
their mail service Gmail (Google, USA). The seller sends no mailings or
advertising to them.

You can also ask the seller questions in Telegram: the link is on the site
and in “About”. Messages there go through Telegram and under its rules, so
send your TIN (ՀՎՀՀ) and your acceptance of the terms by email.

The seller uses letters and messages with feedback, questions and
suggestions only to reply and to fix and improve the app; they are passed
only to the mail service and to Telegram that carry them, and the seller
deletes them a year after replying. Do not send your backup password or a
backup file in them.

## 6. Account on the site

When the buyer account is open on the site, you can create one to see your
orders, keys and receipts from any device. It is optional: you can buy
a key, open the order page and get the receipt without it. The app does not
need it, and no app data is in it. The site's server keeps in its database:

1. your email address, which is also the sign-in name, the language of the
   emails, the edition of this policy you accepted and a hash of your
   password: a string from which the password cannot be learned; the site
   does not keep the password;
2. when the account was created, when the email was confirmed, when someone
   last signed in and when you were warned that it would be deleted;
3. which orders belong to it and when they were added: an order made after
   signing in is added by itself, an earlier one you add yourself;
4. sign-ins: a hash of a random number, when you signed in and until which
   day the sign-in lasts, no longer than 30 days;
5. links from emails: a hash of a random number, what the link is for and
   until when it works: a day for confirming the email, an hour for a new
   password;
6. which emails were sent to you in the last day and when;
7. failed sign-ins: how many and when, by a hash of the email entered,
   whether or not it has an account; they are erased an hour after the last
   one.

The account holds no name, phone or IP address. How many times people on the
whole site tried to sign in or asked for an email, the server counts without
email addresses.

The sign-in is held by one cookie: it is needed only for signing in, lasts
no longer than 30 days, and neither the page's script nor the app can read
it. The site's pages also remember in your browser that someone signed in
here, the numbers of the orders opened from “My purchases”, the first
8 characters of the numbers of those bought after signing in, and that the
account was deleted here. By these records, when the sign-in ends, the
account's orders leave the “Buy” page too, so that on someone else's
computer the next person does not see their keys.

The site receives the password when you create an account, sign in, change
the password or delete the account; it checks the password and does not keep
it. Cloudflare, through which the request goes, may compare the email and
the password with its own list of leaks: the site learns from it only
whether such a password is among the leaked ones, and asks you to choose
another.

The server sends the account emails through Cloudflare's email service: it
receives your email address and the email itself, and it keeps the details
of the email — to whom, when and whether it arrived — under its own rules.
There are six kinds of emails: confirm your email; an account with this
email already exists; set a new password; the account has been deleted; it
will be deleted in 30 days unless you sign in; it has been deleted because
no one signed in for three years. There are no mailings or advertising among
them.

These data are needed only to let you in, to show your orders, to give you
back your access and to keep others out. The seller looks at them when
answering your letter or stopping a flood of registrations, and passes them
to no one but Cloudflare unless the law requires it. The basis is
your consent: you give it by ticking the box when you create the account and
withdraw it by deleting the account.

You can delete the account any day on its page, with the password: the email
address, the password hash, the sign-ins and the links are erased at once,
and an email tells you about it. If you forgot the password, set a new one
by the link from an email or write to the seller from the same address. By
itself the account is deleted after 7 days if the email was not confirmed,
and when no one has signed in for three years; an email comes 30 days before
that. The orders stay with the seller without your email: how long they are
kept and why is in section 5.

Someone else may have entered your email; then you get an email asking to
confirm it. You do not need to do anything: without confirmation such an
account is deleted together with the email address after the same 7 days.

## 7. Your rights

You may ask the seller which of your data they hold, why and on what basis
they keep it and to whom they may pass it, and demand that data which is
incomplete, inaccurate, outdated or unnecessary for these purposes be
corrected, blocked or deleted. The seller tells you which data they hold
within 5 days of a written request, and corrects or deletes at once or,
if that is impossible, within 3 business days. A refusal is given in
writing, with the reason, within 5 days. Write from the email you bought
with or, if you paid by card, attach the address of the order page; about an
account, write from its email; an electronic signature also works. That is
how the seller knows it is you. You may complain to the authorized body for personal data protection
or to a court.

The data in the app you delete yourself: clearing the site data in the
browser erases everything, so make a backup first.

## 8. Changes

A new edition is published here with its date, and the app tells you about
it in the “What's new” window.
