---
title: Why we created rusticdoc
description: Nine years of demand letters, four ways of making them and what each one taught us about who should own a document.
date: 2026-12-28
author: Vincent Mosoti
tag: Story
cover: ../../assets/blog/why-we-created-rusticdoc.png
coverAlt: Four stops on a path from 2017 to 2026. A Blade view, a Word file with Gotenberg, a Word file with Carbone tags and a Word file with rusticdoc tags beside its finished PDF.
---

rusticdoc didn't start as a product. It started as a demand letter.

We build [SmartCollect](https://smartcollectapp.com), software for debt collection. The document it sends most is the demand letter. When a loan falls behind, it's the notice that tells the customer how much is overdue, since when and what happens next. Every client words that letter differently and every client changes its mind about the wording.

Since 2017 we've made that letter four different ways. This is the story of the first three, where each one ran out and how the fourth became rusticdoc.

## 1. The letter in our code

The first demand letter in SmartCollect was a Blade view. SmartCollect is a Laravel application, so this was the natural thing to do: write the letter as HTML, fill it with the case's data and print it to PDF.

Blade gave the letter everything it needed. An `@if` for the paragraph that only applies after 60 days. An `@foreach` for the table of missed instalments. Any formatting PHP can do.

What it didn't give was a way in for the client. The letter was a file in our repository. When a credit manager wanted the second paragraph reworded or the logo moved to the right, that was a ticket, then a developer, then a deploy.

![A Blade view named demand_letter.blade.php holds the letter's wording and its conditions. Beside it, a client's request to reword a paragraph goes to a ticket, then a developer, then a deploy.](../../assets/blog/why-we-created-rusticdoc-1.png)

With one client, that's fine. With every new client arriving with its own letterhead and its own wording, we were keeping other people's stationery in our codebase.

## 2. A Word file and Gotenberg

SmartCollect Bank, SmartB for short, is a version of SmartCollect dedicated to financial institutions. There we came at the letter from the other end. The letter became a Word file, laid out in Word, with a placeholder such as `{{Name}}` wherever data goes. A small engine of our own swapped each placeholder for its value and [Gotenberg](https://gotenberg.dev) converted the result to PDF.

Two things got better at once. The letters looked like real stationery, because they were made in the tool stationery is made in. And Gotenberg is very good at what it does: one container, a clean HTTP API and a PDF that comes straight back.

But Gotenberg converts what you send it. Filling a template isn't its job, so the filling was still ours. A placeholder could only be something our code already knew how to fill. A new field, a paragraph for some customers only, a row per missed instalment: each was still a change to code.

![A Word file with placeholders goes to our own code, which swaps each name it knows for a value and posts the file to Gotenberg, which returns the PDF. A new field or condition is still a change to our code.](../../assets/blog/why-we-created-rusticdoc-2.png)

The template was a Word file now. The client still couldn't change what it said without us.

## 3. Carbone and two tag languages

[Carbone](https://carbone.io) was the first tool that handed the template to the client. You type tags such as `{d.customer.name}` into a Word document, send the document with JSON and get the filled file or a PDF back.

That was the breakthrough. For the first time a client could open their own letter in Word, reword it, move things around and upload it. SmartCollect's letters ran on Carbone until November 2026.

What we never got was one way of writing a tag. By then SmartCollect had templates in three places: SMS, email and letters. The SMS and email templates were written in Twig. The letters were written in Carbone's tags. So the same field had two spellings: `{{ customer.name }}` in an SMS and `{d.customer.name}` in the letter that followed it. A condition or a loop differed more.

![The same field, condition and loop written twice: once in Twig for SMS and email templates, once in Carbone tags for letter templates. The client can edit the letter, but there are two tag languages in one product.](../../assets/blog/why-we-created-rusticdoc-3.png)

Neither is wrong. Carbone puts everything in one compact tag and plenty of teams like that. But our clients' staff had to learn both, our support team had to explain both and every variable in the product was documented twice.

## 4. Both at once

By then, what we wanted was easy to say.

From the Word world: the client owns the document. They make it in Word and they change it in Word.

From the Blade world: a real template language, with conditions, loops and filters, written the same way wherever a template appears.

rusticdoc is those two things together. A template is an ordinary Word, Excel, PowerPoint, HTML or text file. The tags are Jinja-style, which reads like the Twig our clients already knew. Here's the middle of a demand letter for an overdue loan, as it's typed into the Word file:

```text
RE: {{ "FINAL DEMAND" if days_overdue > 60 else "REMINDER" }}
FOR {{ arrears | currency("KES") }}

Your loan {{ loan }} went into arrears on {{ arrears_since | date("%d %B %Y") }}.
The amount overdue is {{ arrears | currency("KES") }}
({{ arrears | words }} shillings).

{% if days_overdue > 60 %}
Unless we receive payment within {{ notice_days }} days, we will refer this matter
to our advocates.
{% else %}
Kindly settle this amount at your earliest convenience.
{% endif %}
```

Sent with a loan that is 83 days in arrears, it comes back as:

```text
RE: FINAL DEMAND
FOR KES 36,300.00

Your loan LN-2041 went into arrears on 06 October 2026.
The amount overdue is KES 36,300.00
(thirty-six thousand three hundred shillings).

Unless we receive payment within 7 days, we will refer this matter
to our advocates.
```

At 20 days in arrears, the same template writes a reminder instead. Nobody touched code for either.

![A Word template with rusticdoc tags, filters and a condition goes through one request and comes back as a finished demand letter PDF. The same tags work in Word, Excel, PowerPoint, HTML and text templates.](../../assets/blog/why-we-created-rusticdoc-4.png)

The tags are the part our clients see. Three other things came out of the earlier attempts.

**A missing value is an error.** Once the client owns the template, typos happen. A letter that opens "Dear ," and demands "KES " must never reach a customer. If a tag has no data, rusticdoc stops and answers with an error that says where. SmartCollect now checks every letter template the moment it's saved.

**One request does the lot.** Filling, converting and finishing used to be three pieces we held together ourselves. Now one request fills the template, converts it to PDF and, if you ask, makes it PDF/A, merges it with other files or signs it.

**One container.** The engine is written in Rust and runs beside your application. LibreOffice converts the Office files and HTML goes through a layout engine made for print.

## Moving SmartCollect over

On 26 November 2026 SmartCollect's letters moved from Carbone to rusticdoc.

The layouts carried over untouched, because both tools read ordinary Word files. Only the tags changed. We wrote a converter that rewrote the tags in each client's template and listed anything it couldn't translate with certainty, for a person to look at.

That converter had to read three generations of our own history: the `{$name}` tags of our older templates, Carbone's `{d.name}` and Twig. It was a fair summary of the journey.

Today a letter is written the way the SMS beside it is: `{{ customer.name }}`, `{% if %}` and a filter after a `|`.

## It was never about demand letters

Nothing in rusticdoc knows what a debt is. An invoice, a certificate, a contract or a payslip is the same problem: someone who isn't a developer knows what the document should say and should be the one who changes it.

So rusticdoc is its own project. The engine is open source under the Apache-2.0 licence. [rusticdoc Cloud](/cloud/) runs the same engine for you if you'd rather not run it yourself.

Gotenberg and Carbone are good tools and each got us part of the way here. If you need a browser to print live web pages, Gotenberg is the better fit. If you already have many Carbone templates working, porting them may not be worth it. We wrote a comparison with each that tries to be fair to both: [rusticdoc and Gotenberg](/docs/compare/gotenberg/) and [rusticdoc and Carbone](/docs/compare/carbone/). The second includes a table for moving templates across.

## Try it

You need Docker and about five minutes. Start the engine:

```bash
docker run -d -p 9027:9027 ghcr.io/crafted-systems/rusticdoc:0.10.3
```

Then fill a first letter:

```bash
cat > letter.txt <<'EOF'
Dear {{ customer.name }},
Your loan is {{ arrears | currency("KES") }} in arrears
({{ arrears | words }} shillings).
EOF

curl http://localhost:9027/v1/render -o letter.pdf \
  -F template=@letter.txt -F steps=convert \
  -F 'data={"customer":{"name":"Amani"},"arrears":36300}'
```

The [quickstart](/docs/start/quickstart/) takes it from there and the code is [on GitHub](https://github.com/crafted-systems/rusticdoc). If you've been through a journey like ours, we'd like to hear where yours ended up.
