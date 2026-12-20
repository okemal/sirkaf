# Participant Safety Protocol — Community & Expert Review

> **Status: DRAFT. Not yet approved. Do not use it to approach anyone until the first advisors have reviewed and amended it.**
>
> This protocol governs every conversation Sirkaf has with a person acting in a lived-experience, clinical, legal, or translation capacity. It exists because **asking trans people in hostile jurisdictions for help creates risk for them, not just for the project**. It implements `PLAN.md` Slice 7A and is a prerequisite for that slice.
>
> The people this protocol protects should be the ones who approve it. It is written to be amended by them.

---

## 1. Core commitments

These are not aspirational. Each is a rule the project accepts, and a participant can hold us to it.

1. **Participant safety outranks the project schedule.** If a conversation, a question, or a publication decision creates risk for a participant, we stop or change it. We do not weigh it against shipping.
2. **"No" requires no justification.** A participant may decline any question, any topic, any format, or the whole request — without explaining, and without it affecting whether they are asked again.
3. **Withdrawal is unconditional and immediate.** A participant may withdraw at any time, before or after contributing, and ask for prior contributions to be removed. We do not ask why.
4. **We never ask anyone to take a risk we would not take ourselves.** If a disclosure would be unsafe for us, we do not ask for it from them.
5. **We do not ask people to represent a group.** A participant speaks for themselves. We do not treat one person as the voice of trans people, of Kurdish speakers, or of any community.
6. **We do not collect what we do not need.** If the project can answer a design question without personal information, it must.
7. **We tell participants the truth about our limits** — including the ones in §5 — before they agree, not after.

---

## 2. What could go wrong (threat model for participation)

Being associated with this project can carry consequences that have nothing to do with the project's intent. At minimum, assume:

| Risk | Example |
| :--- | :--- |
| **Identification as trans or as an advisor** | A participant's association with trans health content is visible to family, employer, landlord, school, or authorities. |
| **Legal or administrative exposure** | In some jurisdictions, association with trans advocacy or health material carries legal, professional, or immigration risk. |
| **Employment, housing, or family consequences** | Being known to have contributed can affect a person's job, tenancy, or family safety. |
| **Digital traces** | Git commit authorship, GitHub accounts, issue comments, email headers, document metadata, EXIF in screenshots, cloud sync of notes. |
| **Device inspection** | A shared, monitored, or seized phone reveals messages, files, or app installs. |
| **Targeting by hostile actors** | Contributors to trans resources are targets for doxxing, harassment, and impersonation. |
| **Emotional harm** | Being asked to revisit medical experiences, discrimination, or trauma in order to "explain" a need. |
| **Tokenism and misrepresentation** | Being quoted as representative of a community, or having a nuance flattened in a summary. |

This list is not exhaustive. **Participants are the experts on their own risk**, and if a participant's assessment differs from ours, theirs wins.

---

## 3. Rules

### 3.1 Identity and attribution

- **Nothing identifying goes in the repository — ever.** No names, no locations more specific than country or region, no employers, no photographs, no voice recordings, no handles, no profile links.
- **Credit by role only** (`lived-experience advisor — Arabic`, `legal reviewer — TR`), unless a participant explicitly asks to be named and understands that repository history is public and effectively permanent.
- **The project does not require participants to have a GitHub account.** Contributions are relayed by the maintainer, who commits as themselves. A participant is never asked to publish under their own identity.
- If a participant chooses to commit directly, we tell them first that **git authorship metadata is public and durable**, and that "deleting" a commit does not remove it from history or from clones.
- Notes, transcripts, and raw material are **never committed** — see `docs/community/README.md`.

### 3.2 Recording and note-taking

- **No audio or video recording by default.** If a participant prefers asynchronous text, that is the default format.
- Any recording requires explicit, specific, revocable consent, and is destroyed after the notes are written. "It's easier for me" is not a reason.
- **Notes are de-identified at the moment of writing**, not cleaned up afterwards. Write "participant in their 30s, uses Android 8, shares a phone" — never anything that narrows a person down.
- Do not record demographic detail beyond what the specific design question requires. Age bracket, language, and general region are usually enough.
- Destroy raw notes on a schedule (default: 90 days) or immediately on request.

### 3.3 Channels and platforms

- **The participant chooses the channel.** Encrypted messengers are the default suggestion; the project does not require any specific platform.
- Do not use tools that force real-name accounts, automatic cloud backup, or meeting recording.
- Do not send files that would be revealing if the participant's device were inspected without asking first.
- Strip EXIF and other metadata from any screenshot or image before it enters the project.

### 3.4 What we never ask

The project **does not ask** a participant about:

- medical history, current or past treatment, or lab results;
- legal status, citizenship, or immigration status;
- gender history, sexual history, or trauma history;
- anything about their body, their family, or their safety arrangements;
- any detail that would identify them to a third party.

If a participant volunteers such information, **it is not recorded** — not in notes, not in summaries, not in the decision log.

The underlying rule: *we ask about needs, not narratives.* "What would you need in that situation?" is a design question. "Tell me what happened to you" is not.

### 3.5 Withdrawal — and its honest limits

- A participant may withdraw at any time, without giving a reason, and may ask for their prior contributions to be removed.
- On withdrawal: remove their contributions from the repository and the decision log, stop contacting them, and do not reference the withdrawal in any published artifact.
- **Honest limit — read this before inviting anyone:** a contribution that has already shipped inside a knowledge pack **cannot be removed from users' devices**, and **Sirkaf currently has no retraction or correction channel** (`PLAN.md` Slice 7B is not implemented). Until 7B exists, every contribution must be treated as irreversible.
  - Tell participants this plainly, before they contribute.
  - Because of it, **do not collect anything a participant might later need to withdraw** — no personal detail, no quotes, no attributed statements.
  - Do not promise a retraction mechanism as if it exists. It does not yet.

### 3.6 Compensation

- Where funding allows, participants are paid for their time. Unpaid labour from marginalized people is a project choice, not a necessity, and should be named as such.
- **Compensation is never contingent on agreeing with the project**, on answering a particular question, or on continuing.
- "Exposure" is not compensation.
- Payment can itself create a record linking a person to the project. Ask the participant what payment method is safe for them, and **treat "no payment" as a complete answer**.
- The project does not give tax, legal, or benefits advice; if payment could affect a participant's situation, that is theirs to weigh, and we say so.

### 3.7 Publication of findings

- Findings are published **de-identified**, in aggregate, in `docs/community/`.
- **No attributed quotes, no case studies, no "user stories" with identifying detail.** A paraphrase that could identify someone is still identifying.
- A summary is not published if any participant objects to how they are represented in it.
- The decision log records what changed and what was rejected — **without** linking any change to a specific participant.

### 3.8 Clinical, legal, and translation reviewers

- Reviewers are credited by **role** by default; being named is their decision, and for clinicians and lawyers it may interact with professional obligations — they should decide, not us.
- We do not ask a reviewer to endorse the project, only to review specific content. "Reviewer" is not "supporter".
- A reviewer's disagreement is published as a disagreement. We do not average away a dissenting clinical or legal opinion.
- Where a reviewer identifies a risk to patients or clients, that outranks the project's convenience, including release timing.

---

## 4. What this protocol cannot promise

Say these out loud to participants before they agree:

- **We cannot protect a compromised device.** If a participant's phone or accounts are monitored, nothing we do prevents that.
- **We cannot erase what is already public.** If a participant's own accounts are linked to their identity, anonymity here does not undo that.
- **We cannot provide legal protection, immigration advice, or emergency support.** Sirkaf is offline software and cannot contact help on anyone's behalf.
- **We cannot guarantee anonymity against a determined adversary** with access to the participant's device, accounts, or network.
- **We cannot remove a contribution from packs already in users' hands** (§3.5).
- **We cannot promise the project will continue.** A single maintainer, one pinned key, and no funding mean the project may stall or stop. Participants should know that before investing time.

---

## 5. Checklists

### Before first contact

- [ ] This protocol has been reviewed and amended by at least one lived-experience advisor.
- [ ] Appendix A has been sent, in the participant's language, and they have had time to decide without pressure.
- [ ] The channel is the participant's choice and is encrypted.
- [ ] We can state plainly what we are asking, how long it will take, what we will do with it, and what we cannot promise (§4).
- [ ] We have checked we are not asking for anything on the §3.4 list.

### During

- [ ] Confirm at the start: no recording, notes are de-identified, any question can be skipped, they can stop at any time.
- [ ] Ask about needs, not narratives. Do not ask for personal disclosure.
- [ ] Do not pitch, defend, or correct the project or the app. Do not explain why a decision was made unless asked.
- [ ] Do not treat one participant as representative of a group.
- [ ] Stop immediately if the participant signals discomfort, fatigue, or risk — including indirectly.

### After

- [ ] Ask what they want removed from the notes before anything is written up.
- [ ] Confirm what will and will not be published, and who will see it.
- [ ] Ask whether they want to review the summary before publication.
- [ ] Offer a plain-language report back on what changed because of the conversation.
- [ ] Destroy raw notes on schedule or on request.
- [ ] If they contributed something that ships in a pack, remind them of the §3.5 limit.

---

## 6. Incident response

If a participant reports that participation has exposed them to risk, harassment, or unwanted contact:

1. **Stop.** No further contact about the project unless they initiate it.
2. **Remove** their contributions and any reference to them from the repository and decision log.
3. **Do not investigate the participant's circumstances** or ask for details that could increase their exposure.
4. **Do not publish anything about the incident** that could identify them — including in a "lessons learned" note, unless they explicitly ask for it and it cannot identify them.
5. **Fix the cause** — if a process in this protocol allowed it, amend the protocol and say so.

The project does not have the capacity to provide legal, financial, or relocation help. Pretending otherwise would be a further harm; say what we can and cannot do.

---

## Appendix A — Participant-facing summary

*Send this before a participant agrees to anything. Translate it into the participant's language — and have the translation reviewed, because a mistranslated safety notice is a safety failure. It should be short enough to read on a phone.*

> **What we're asking**
>
> We are building a free, offline app with health and legal information for trans people. Before we build more, we want to ask people who would actually use it what they need — and what we have got wrong.
>
> **What it involves**
>
> A conversation of about 30–60 minutes, by whatever channel you prefer. There is no recording. You can skip any question, stop at any time, or say no to the whole thing. You don't need to explain.
>
> **What we will never ask**
>
> We will not ask about your medical history, your legal or immigration status, your gender or sexual history, or anything that could identify you. If you tell us something like that, we won't write it down.
>
> **What we write down**
>
> Only what you say about what you need. No names, no locations, no quotes that could be traced back to you. Raw notes are never put in the repository and are deleted.
>
> **What we can't promise**
>
> We can't protect a phone or account that someone else is monitoring. We can't offer legal, medical, or emergency help — this app is offline and can't call anyone. And if something you tell us ends up in a released version, we currently have no way to pull it back from people's phones. We are working on that, but until it exists, please treat anything you contribute as permanent.
>
> **Payment**
>
> If we can fund it, we pay for your time. It is never conditional on agreeing with us. Payment can leave a record, so tell us what is safe for you — "no payment" is a complete answer.
>
> **Withdrawing**
>
> You can withdraw at any time, including after the conversation, and ask us to remove what you contributed. We won't ask why and we won't contact you again.

---

## Appendix B — Consent record

The project stores **no identifying consent record**, because a record of who participated is itself a risk. What is recorded instead, in the decision log, is a de-identified line: role, language/region, date range, and whether the participant asked to review the summary.

If a participant asks for written confirmation of what they agreed to, we provide the summary in Appendix A plus a short plain-language note. That note states what was agreed; it does not create a record in the repository.
