# Iced Component Studio Constitution
Version: 1.0.0 (draft) | Date: 2026-12-14

## I. Library-first
Components MUST live in `studio-ui`; gallery code MUST depend on the library and never the reverse. Caller owns State and Message. Components MUST accept caller-defined message types.

## II. Design system first
The canonical JSON token file MUST generate the Rust constants. Components MUST use semantic colors and shared spacing/radius/font scales. No duplicate theme constants in consumers.

## III. Accessibility by design
Use explicit labels, meaningful text status and native controls. Aim for applicable WCAG 2.2 AA criteria; keyboard, focus, contrast and screen-reader behavior require evidence, not assertions.

## IV. Quality and portability
Use safe Rust in project crates, minimal dependencies, CPU renderer baseline, optional WGPU; test Windows and Linux. Do not claim CI, runtime, visual or UAT PASS without recorded execution. No external service is required to use the gallery.

## V. Spec-driven workflow
For each feature: specify, clarify if necessary, plan, tasks, consistency analysis, implement, converge. Update README checkpoint, evidence, and scope. No release until gates pass. Review constitution changes explicitly.
