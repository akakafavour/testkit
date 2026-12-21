---
name: form-design
description: >-
  Design web and app forms: field layout, input types, autocomplete, validation timing, errors, multi-step, save/resume, checkout, payment, address, file upload, date/time, settings, search/filter, accessibility. Use for any form or data-entry flow. Triggers: form, input, validation, error message, checkout, payment, address, file upload, multi-step form, settings form, search, filter, OTP.
---

# Form Design

## Layout
- Single column; labels above fields; placeholders are examples, never labels.
- Mark required vs optional clearly; don't asterisk every field if most are required.
- Group related fields; order follows the user's mental model.
- One primary action; secondary cancel/reset; destructive separated.
- Progressive disclosure for advanced/rare fields.
- Mobile: short forms; sticky submit if long; respect safe areas.

## Inputs
- Correct `type`, `inputmode`, `autocomplete`, `enterkeyhint`.
- Email: `type=email`, `autocomplete=email`, `inputmode=email`.
- Phone: `type=tel`, `inputmode=tel`.
- Number: `inputmode=numeric|decimal`; allow paste.
- Password: `autocomplete=current-password|new-password`; show/hide.
- OTP: `inputmode=numeric`, `autocomplete=one-time-code`, paste allowed.
- Date/time: native pickers where possible; timezone explicit.
- File upload: accept types, size limits, progress, cancel, retry, preview;
  drag-drop + keyboard alternative; mobile camera.
- Custom selects/comboboxes: keyboard accessible, searchable.

## Validation and errors
- Validate on blur or after input settles; not every keystroke aggressively.
- On submit: error summary with links to fields, focus first error.
- Error text: what happened, how to fix; near field; `aria-describedby`;
  `aria-invalid`.
- Preserve input on error; never clear the form.
- Distinguish warning vs error; success confirmation.
- No shake/color-only errors.

## Multi-step
- Progress indicator; clear step names; back preserves data.
- Save progress/draft; resume; allow editing previous steps.
- Review step before submit; confirmation after.
- Don't split without a reason.

## Checkout and payment
- Cart summary visible; order total; taxes/shipping clear.
- Address autocomplete; country-specific formats; billing same as shipping toggle.
- Payment methods: wallets (Apple Pay/Google Pay), cards, saved cards, local
  methods.
- Card fields: `autocomplete` `cc-number`, `cc-exp`, `cc-csc`; formatting;
  validation; never store raw.
- Handle 3DS, declined, timeout, network error; preserve cart and form;
  idempotency to prevent double charge.
- Review step; confirmation with order number; email receipt.
- Guest checkout where possible; account optional.

## Settings and bulk
- Settings: sections by task; save state clear; dirty warning; autosave vs
  explicit save; reset defaults; dangerous zone separated.
- Bulk actions: selection model, partial selection, destructive confirmation,
  undo where possible.
- Unsaved changes: warn on navigation; preserve draft.

## Search and filter
- Search input with suggestions, recent, clear; no-results state with recovery.
- Filters: applied chips, clear all, counts, URL state, mobile bottom sheet.
- Don't hide filters without a visible trigger.

## Accessibility
Labels, descriptions, errors, focus order, keyboard, screen reader
announcements, target size, contrast, reduced motion.
Error summary and field association; `aria-live` for async validation.
No placeholder-as-label; don't disable submit without explanation.

## Output
Form spec: fields, type, label, helper, autocomplete, validation timing, error
text, states, layout, mobile behavior, accessibility, success and recovery.
