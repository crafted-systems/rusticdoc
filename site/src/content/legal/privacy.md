# Privacy Policy

Last updated 30 December 2026.

This policy says what personal data rusticdoc Cloud handles, why, for how long and who else handles it. The service is run by Crafted Systems Limited, of P.O. Box 750-00520, Nairobi, Kenya, with its office at Astrol Building, 4th Floor, Thika Road, Nairobi ("we", "us").

## 1. Two roles

- **For your account**, we decide what is collected and why. We are the controller of that data.
- **For what you send to be rendered** (templates, data and the documents made from them), you decide, and we only follow your instructions. You are the controller and we are your processor. If those files hold personal data about your own customers or staff, you are responsible for telling them.

## 2. What we keep about you and your organisation

- **Your account:** your name and email address. If you sign in with a provider, also which one, the profile picture it gives and the tokens it issues to us for that sign-in.
- **Your sessions:** when you signed in, the network address and the browser you signed in from, so that you can be kept signed in and so that misuse can be traced.
- **Your organisation:** its name and country, its members and their roles and the email addresses of people it has invited.
- **Where your sign-up came from:** the name of the website that sent you to us, such as `news.ycombinator.com`, and any campaign labels on the link you followed, such as `utm_source=newsletter`. We keep the site's name only, never the address of the page, and nothing that names you. It tells us which channels bring organisations to the service.
- **Usage:** how many documents were made each day, kept for about 13 months (400 days; older days are removed the next time the history is opened) and the totals for each billing period.
- **Billing:** the plan, payments and invoices. We do not receive or keep card numbers or M-PESA PINs: those go to the payment provider.
- **The audit log:** who did what in the organisation (for example created a key, changed a role, cancelled a plan), kept for one year.
- **Sign-up checks:** when an organisation is created we look at the email address and its domain, the organisation's name, the country you gave and the network address and country the request came from, to stop abuse. Counts of sign-ups from one network address (kept an hour) and from one mailbox (kept 90 days) are stored in hashed form. A sign-up we are unsure about or refuse is put in a queue for our staff with the email address, the organisation's name and the reasons. Such a record is kept until one year after the review is closed and is then deleted; one we refused outright is closed from the start.
- **Messages you send us**, such as an email to support.

## 3. What we keep of what you render

- **Templates, assets, fonts and pipelines** you store are kept until you delete them or the organisation is deleted.
- **The data you send with a render** is used to make the document and is not kept. For a background job, the request waits in temporary storage until the job has run, which is normally seconds and at most 24 hours when the organisation is at its limits. The one exception is data you save in a pipeline that runs on a schedule: it is kept with the pipeline until you change or delete it.
- **The document made** is not kept. A direct render is sent straight back. A background job's file is deleted as soon as it has been delivered in full to your webhook address or storage bucket. One that you collect yourself, including when your webhook is only told that the job is ready, waits for up to an hour and is then deleted. While a delivery to your address is failing and being tried again, the file is kept until the tries end, which can be a little over a day.
- **A record of each background job** (when it ran, whether it worked, where it was delivered, not its contents) is kept for 30 days.
- **Webhook and bucket settings.** Secrets you give us to reach your own systems are stored encrypted.

We do not read your templates, data or documents except where needed to run the service or to look into a fault or abuse.

## 4. Why we use it

- To run the service you signed up for: your account, your organisation, rendering and delivery.
- To bill you and to keep the tax and accounting records the law requires.
- To keep the service safe: sign-up checks, rate limits and the audit log.
- To email you about your account: sign-in links, invitations and payment reminders. We send no marketing email.
- To know which channels bring people to the service: where a sign-up came from.
- To know how many people visit rusticdoc.com and the dashboard and how fast their pages load: the visit counts of section 7.

Where the law asks for a legal basis, these are: the contract with you, our legal obligations and our legitimate interest in keeping the service secure, in knowing which channels bring people to it and in knowing how its pages are used.

## 5. Who else handles it

We use these companies to run the service. Each handles only what its part needs.

- **Cloudflare** hosts the service and its storage, sends our email, counts visits to rusticdoc.com and the dashboard (Web Analytics, section 7), runs the check that tells people from robots at sign-in (Turnstile) and runs the model used in sign-up checks. That model is given the email address's domain, the organisation's name, the two countries and the findings of our own rules, and nothing else.
- **Paddle** takes payment and handles tax for customers outside Kenya, as the merchant of record. We give it the payer's email address and the organisation's name, and you give it your payment and billing details in its payment window.
- **Paystack** takes payment for customers in Kenya. We give it the payer's email address and the organisation's name, and you give it your card or M-PESA details on its payment page.
- **Google, GitHub or Microsoft**, only if you choose to sign in with one of them.
- **Zoho** issues our invoices to customers in Kenya, and to no one else. We give it what an invoice needs: the organisation's name, its billing email address, any tax number and the amounts paid.
- **eTIMS**, the electronic tax invoice system of the Kenya Revenue Authority, receives the details of each invoice to customers in Kenya, as VAT law requires. It is used for customers in Kenya only.

We do not sell personal data, and we show no advertising.

## 6. Where it is kept

What we keep is held by the providers named in section 5. They may handle data in other countries, including the United States. Where the law requires safeguards for such transfers, they rely on the standard contractual terms those providers offer.

## 7. Cookies

The dashboard sets the cookies needed to keep you signed in and keeps a few settings in your browser's own storage, such as whether you are working in test or live.

To know where a sign-up came from (section 2), rusticdoc.com notes the name of the website that sent you and any campaign labels on the link, in your browser's storage for that tab, and adds them to its links to the dashboard. The note goes when you close the tab. The dashboard keeps the same in your browser's storage for up to 30 days, or until you create an organisation, and sends it to us only then. No cookie is used for this and nothing follows you to other websites.

To count visits and to see how fast pages load, rusticdoc.com and the dashboard run Cloudflare Web Analytics. Its script tells Cloudflare the address of the page, the website that sent you, how long the page took to load and the kind of browser and device. Cloudflare adds the country the report came from and does not keep the network address. The script sets no cookie, keeps nothing in your browser's storage and does not follow you to other websites. The counts are not tied to your account.

Apart from that, there are no advertising or analytics cookies or scripts. Two parts come from others and may set their own cookies to do their work: the check at sign-in, run by Cloudflare Turnstile, and, outside Kenya, Paddle's payment window at checkout.

## 8. How long

- Your account and organisation: until you delete them.
- Audit log lines: one year.
- Daily usage counts: about 13 months.
- Where a sign-up came from: until the organisation is deleted.
- Sign-up counts: an hour by network address, 90 days by mailbox. Sign-up review records: one year after the review is closed.
- Background job records: 30 days.
- Payments, invoices and tax records: as long as tax and accounting law requires (5 years in Kenya), also after an organisation is deleted.

When an organisation is deleted, its templates, assets, fonts, pipelines, keys, members and settings are removed, with the record of where its sign-up came from. What stays is its record, renamed "Deleted organisation", with its billing account (including any tax number), payments, billing events and tax filings, its usage counts, notes our staff made about it and its audit log lines until they expire. Audit log lines can name members' email addresses.

When you delete your account, your name, your email address, your sessions and your sign-in details are removed, with your place in every organisation and every invitation you sent or were sent. What an organisation made stays with it, including API keys you created there: these name whoever made them only by an internal number, which leads to nobody once the account is gone. What also stays is each organisation's audit log lines until they expire: lines that named your email address, where you were invited or joined, name that internal number instead. Its billing records stay, and so do the sign-up check records listed above. Counts of mail sent to your address, which we keep for an hour under a hashed form of it to limit how much is sent, are gone within a day. Backups of our database can hold deleted rows for up to 30 days and then they are gone too. A payment provider that was given your email address for a payment keeps its own records. If you signed in with Google, GitHub or Microsoft, we delete what they gave us, but the permission you gave them stays until you remove it in your account with them. If you deleted an organisation in the 30 days before, a count of that is kept under a hashed form of your address until 30 days after the last one, so that deleting an account is not a way round the limit on how many organisations one person may have.

## 9. Your rights

Depending on where you live, you may have the right to see the personal data we hold about you, to have it corrected or deleted, to object to or restrict how we use it and to take it elsewhere.

- An owner can export everything an organisation keeps from its Settings screen, apart from secrets. An admin's export leaves out billing.
- An owner can delete an organisation from its Settings screen, once any paid plan is cancelled.
- You can delete your own account from the Settings screen. If you signed in more than 15 minutes ago, we ask you to sign in again first. If you are the only owner of an organisation, give it another owner or delete it first. If you are an owner of one with a paid plan, cancel the plan first.
- For any other request, write to [support@rusticdoc.com](mailto:support@rusticdoc.com). We answer within 30 days.

You may also complain to your data protection authority. In Kenya that is the Office of the Data Protection Commissioner.

## 10. Security

Data is encrypted on its way to us and where it is stored. An API key is stored only as a hash, with its first few characters so you can tell keys apart, so we cannot show a key again after it is made. The management tools our staff use sit behind a separate sign-in. No system is perfectly secure: if a breach affects your data, we will tell you without undue delay.

## 11. Changes

We may change this policy. The new version is posted here with its date, and we email owners before a change that matters applies.

## 12. Contact

Write to [support@rusticdoc.com](mailto:support@rusticdoc.com).
