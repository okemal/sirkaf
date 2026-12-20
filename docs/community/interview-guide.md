# Community Needs-Assessment Interview Guide — `PLAN.md` Slice 7A

> **Status: DRAFT. To be reviewed and amended by the first advisors before use.** Read `docs/community/participant-safety-protocol.md` first — it governs everything here, and its Appendix A must be sent before any conversation.
>
> **Purpose:** to find out what we have got wrong. This guide is written to **falsify** the project's current assumptions, not to validate them. If the findings confirm the plan, that is a weak result, not a good one.

---

## How to use this guide

- **Semi-structured, not a script.** Follow the participant's language and priorities. A question they don't care about can be dropped; a topic they raise that isn't here is usually the most valuable thing you'll hear.
- **30–60 minutes**, in one session or split, in the participant's language, on the channel they chose.
- **No recording.** De-identified notes only (see the recording template at the end).
- **Async text is a first-class option**, not a fallback. Some participants will say more, and more safely, in writing.
- **One participant is not a sample.** Look for patterns across conversations, and record disagreements rather than averaging them away.
- **Their needs, not their story.** Ask what someone in a situation would need — never what happened to them personally (safety protocol §3.4).

---

## Ground rules for the interviewer

1. **Do not pitch.** The app is not the subject. Their needs are.
2. **Do not defend.** If they criticize a decision, don't explain the reasoning unless asked. The criticism is the data.
3. **Do not lead.** Ask "what would you want here?" — not "wouldn't it be useful if…".
4. **Do not correct.** If a participant believes something inaccurate about the app or about their own health, note it as a finding. Correcting it mid-interview turns a research conversation into a teaching session and contaminates the rest.
5. **Silence is fine.** Do not fill it with a sales pitch for the next feature.
6. **Do not ask for personal disclosure.** Not medical, legal, immigration, gender, or sexual history.
7. **Do not ask anyone to speak for a group.** "Some people say X — what do you think?" is better than "what do trans people need?"
8. **Be willing to hear "delete it."** Several questions below exist to give participants permission to say a feature should be removed. If we can't accept that answer, don't ask the question.

---

## Section 0 — Setup and consent

- Confirm the Appendix A summary was received, in their language, and that they had time to decide.
- State plainly: no recording; notes are de-identified; any question can be skipped; they can stop at any time; they can withdraw later and ask for removal.
- State the limits: this app is offline and cannot call help; we can't protect a monitored device; we can't yet retract something that has shipped.
- Ask what they want called in the notes — usually a role and a language/region, nothing more.
- Ask whether they want to review the summary before publication.

---

## Section 1 — Device reality and visibility

*Tests: Android 8 / 2–3 GB RAM assumption; APK sideloading assumption; "app icon is acceptable" assumption.*

- What kind of phone do you use day to day? Do you know roughly how old it is?
- Do other people use or look at your phone — family, partner, colleagues, anyone who checks it?
- Have you ever installed an app that didn't come from the official store? What made that possible or impossible?
- If an app's name and icon made it obvious what it was about, would that be fine, a problem, or a reason not to install it?
- Do you use anything to hide or separate apps? Does it work?
- Do you know anyone who would want this but couldn't install it? What stops them?

**Listen for:** iOS share, shared or monitored devices, inability to sideload, low storage, no private space, or simply "I would never install an app for this."

---

## Section 2 — Discovery and trust

*Tests: "users will find us on GitHub / F-Droid / Obtainium" assumption.*

- If you needed this kind of information and didn't have this app, where would you look first?
- Who would you trust to tell you about a resource like this? Who would you *not* trust?
- What makes you believe a piece of health or legal information is correct?
- If a document said "cryptographically signed", would that mean anything to you? Would it change what you do?
- What would make you suspicious of a resource like this?
- Would you open a file someone sent you in a messenger? What would make you trust or distrust it?

**Listen for:** trusted intermediaries (friends, community orgs, specific messengers), distrust of official sources, distrust of signatures as "techno-jargon", and preferences for word-of-mouth over download links.

---

## Section 3 — Format and situation

*Tests: "an Android app is the right delivery format" assumption.*

- When you actually need this information, where are you and what are you doing?
- What would be most useful in that moment — an app, a web page, a file someone sent you, something printed?
- Have you ever needed information like this while offline, or with very little data?
- Would you print something, or save a file? Where would it live, and who might see it?
- Is there a version of this you'd want to read *before* you were ready to install anything?

**Listen for:** urgency, low connectivity, shared computers, preference for reading in a browser, and whether a printed or file-based version would actually be used.

---

## Section 4 — Content priorities

*Tests: whether PK curves, SI conversion, and syringe math are what people need.*

- Start open: **What questions do you have that you can't easily get answered?**
- Then: What is the hardest part of getting good information where you live?
- If this app could only answer three questions, which three?
- What information do you wish existed that doesn't?
- What is in here that you would never read?
- Is there anything you'd expect to find that isn't here?

Then show the current scope (calculators, PK curves, harm-reduction monitoring, statutory legal summaries) and ask:

- Which of these matter to you? Which feel irrelevant, confusing, or anxiety-inducing?
- Do the calculators and curves feel useful, neutral, or stressful?
- **If you could delete one part of this, which would it be?**

**Listen for:** legal process, cost, access, safety, mental health, community, and practical "how do I actually do this" questions — likely outranking pharmacology.

---

## Section 5 — Trust and verification

*Tests: whether the verification model means anything to users.*

- When you read health information, how do you decide whether to act on it?
- Do you look at where information came from? What sources do you trust, and why?
- Would it help to see who reviewed a piece of information and when?
- If an entry said "not yet reviewed by a doctor or lawyer", would you still use it? What would you want to see instead?
- What would make you stop trusting this app entirely?

**Listen for:** what trust signals are actually legible — reviewer role, date, plain language, "a real person I know used it" — and which signals are noise.

---

## Section 6 — Zero-PHI trade-off

*Tests: the assumption that "nothing is ever saved" is purely a benefit.*

- This app deliberately saves nothing — no history, no logs, no account. Is that a relief, a limitation, or both?
- Where do you currently keep track of things you need to remember — doses, dates, lab numbers, appointments?
- Do you use screenshots, notes, or another app? Does anything about that worry you?
- Would it be useful to produce something you could show a doctor or a lawyer, without the app keeping it?
- If the app could keep something, what would you want it to keep — and what would you never want it to keep?
- Who else might get hold of that record, and what would happen?

**Listen for:** the gap between a principled privacy stance and the practical need to remember and to show a clinician; any appetite for a user-held, stateless export.

---

## Section 7 — AI

*Tests: whether the AI tier is wanted at all. Be genuinely prepared for "no".*

- Do you use AI tools for health or legal questions? Which, and what happened?
- Would you want AI inside an app like this? What would you want it to do?
- Would you trust a summary that isn't written by a person? What would make it more or less trustworthy?
- Would it be useful to have complex text rewritten in plain language? Even if a machine wrote the rewrite?
- What should it never be allowed to do?
- If the AI feature were removed entirely, would you notice?

**Listen for:** prior bad experiences with AI health answers, preference for human-written material, and whether plain-language rewriting is the only genuinely valued use.

---

## Section 8 — Crisis and safety

*Tests: whether the generic "call 112" dialog is helpful or actively harmful.*

- If you were in immediate danger or crisis, what would you actually do?
- Is calling emergency services safe where you live? Has that ever gone badly?
- Who would you contact first — and who would you never contact?
- What would be genuinely useful for an app to show in that moment?
- What would be useless, or make things worse?
- Is there anything an app should *never* say to someone in crisis?

**Listen for:** whether emergency services are safe at all, whether police involvement is a risk, whether a trusted person beats any institution, and what tone is right. **Do not ask the participant to describe a personal crisis.**

---

## Section 9 — Legal information

*Tests: whether statutory summaries match real needs; surfaces the refugee/asylum gap.*

- What do you actually need to know about changing your legal status or documents where you live?
- What part of the process is hardest to get information about?
- If the app's legal information were wrong, what would happen? How would you find out?
- Does the process described here match what you've heard? Anything that sounds wrong or out of date?
- For people who aren't citizens — refugees, asylum seekers, people without documents — is the route here relevant at all?
- What would you want to know that a statute summary can't tell you?

**Listen for:** practical barriers, cost, timelines, who to contact, fear of institutions, and whether a citizen-only procedure is misleading for non-citizens.

---

## Section 10 — Language and readability

*Tests: translation quality and reading level — ask a native speaker directly.*

- Which language would you read this in? Which script?
- Does the wording sound natural, or like a translation?
- Are there words that are wrong, awkward, or offensive?
- Is anything too technical or too long to read easily?
- Would plain-language versions help? What would "plain" look like to you?
- Is anything unclear in a way that could cause harm if misunderstood?

**Listen for:** dialect and script mismatches, terminology problems, register, and reading level. **Ask specifically about anything that could be dangerous if misunderstood** — that is the highest-value answer in this section.

---

## Section 11 — Risk, harm, and what we got wrong

*Highest-priority section. Safety findings outrank everything else in this guide.*

- What could make this app unsafe for someone in your situation?
- What would make you stop using it?
- Is there anything about having it on your phone that worries you?
- If a hostile person found this app on your phone, what would happen?
- If someone else wrote the content and got something wrong, how would that reach you — and how bad would it be?
- What have we got wrong that we haven't asked about?

**Listen for:** everything. This is where the findings that change the plan usually come from.

---

## Section 12 — Wrap-up

- Is there anything you want removed from these notes before I write them up?
- Anything you don't want published, even de-identified?
- Do you want to see the summary before it goes out?
- Would you want to be asked again later, or not?
- Who else should we talk to? (Ask for a *type* of person, not a name, unless they offer to make an introduction.)
- What should we have asked that we didn't?

---

## Question → decision map

Use this to keep interviews tied to decisions. If a question cannot change anything, delete it.

| Question area | Decision it informs | What a negative finding would change |
| :--- | :--- | :--- |
| §1 Device reality | Legacy Android scope; app vs. other formats | Drop or narrow the Android-only assumption; prioritize Slice 7F |
| §2 Discovery & trust | Distribution strategy; verification UX | Replace signature-centric messaging with legible trust signals |
| §3 Format & situation | App vs. web vs. print | Re-sequence Slice 6D (iOS) and Slice 7F (HTML/zine) |
| §4 Content priorities | KB roadmap; calculator investment | Remove or demote features; reorder Slice 7E |
| §5 Trust & verification | Review-status badges; "signed ≠ correct" copy | Redesign trust UI around what users actually read |
| §6 Zero-PHI | Whether any stateless export ships | Add or drop a user-held summary feature |
| §7 AI | Slice 6C (deferred) | Kill it, or restrict it to plain-language rewriting |
| §8 Crisis & safety | Slice 7D directory design | Replace numbers with safer guidance; add caveats |
| §9 Legal | Slice 7C review scope; refugee track | Prioritize a separate non-citizen track; change review order |
| §10 Language | Translation review order | Re-translate, simplify, or split dialect/script |
| §11 Risk & harm | Icon/branding, stealth, content boundaries | Remove content or change branding; treat as blocking |

---

## What not to ask

| Don't ask | Ask instead |
| :--- | :--- |
| "Wouldn't it be useful if the app did X?" | "What would you want here?" |
| "Tell me about your transition." | "What information would someone need at that point?" |
| "What do trans people in your country need?" | "What do you need?" |
| "Do you think this app is safe?" | "What could make this unsafe for someone in your situation?" |
| "Why don't you just install it from GitHub?" | "What makes installing something like this possible or impossible?" |
| "Have you had any bad experiences with doctors?" | "What do you need from a first appointment?" |
| "Would you trust an AI summary?" | "What would make a summary trustworthy?" |

---

## Recording findings

Write notes de-identified, at the moment of writing. Never record medical, legal, immigration, gender, or sexual history, even if volunteered.

```text
Participant: <role> — <language/region>        # no name, no city, no employer
Date range: <YYYY-MM>                          # not an exact timestamp
Format: <async text | voice | in person>
Section coverage: <which sections were covered / skipped>

Findings (needs, not narratives):
- ...

Direct concerns raised (paraphrased, de-identified):
- ...

Anything the participant asked to remove: <yes/no — do not record what it was>

Wants to review summary before publication: <yes/no>
```

**Never write down:** names, handles, cities, employers, family details, medical or legal status, exact dates, or any quote that could identify the speaker.

---

## Turning findings into changes

Findings only matter if they change something. After each round:

1. **Triage by priority, not by ease.** Safety findings > access findings > preference findings. A single credible safety finding can block a release.
2. **Write a decision log** in `docs/community/` recording, for each finding: what was heard, what changed, and — for anything not adopted — **why not**. Rejected suggestions are part of the record, not an embarrassment.
3. **Change `PLAN.md`** where findings invalidate a slice, and note which assumption was falsified.
4. **Report back** to participants in plain language, in their language: what we heard, what we changed, what we didn't, and why.
5. **Never attribute a change to a participant**, and never write a change in a way that identifies who raised it.

The exit gate for Slice 7A requires at least three documented plan, UX, or content changes traceable to findings — **or documented reasons for declining them**. Both outcomes are acceptable; silently ignoring findings is not.
