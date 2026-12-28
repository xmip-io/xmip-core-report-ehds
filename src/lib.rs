#![forbid(unsafe_code)]
//! The EHDS, Regulation (EU) 2025/327 on the European Health Data Space,
//! in force since 2025-03-26 and applying from 2027-03-26 (Article 105),
//! its rules on EHR systems from 2029-03-26 for the first group of priority
//! categories and from 2031-03-26 for the second (ADR-0072, amendment
//! 2026-12-09). Read beside PDL, which Swedish care providers keep to now.
//!
//! An EHR system is software that lets the priority categories of personal
//! electronic health data be stored, intermediated, imported, exported,
//! converted, edited or viewed, intended for healthcare providers (Article
//! 2(2)(k)); its harmonized components, the European interoperability and
//! logging components (Article 2(2)(n)), meet the essential requirements of
//! Annex II. Chapter III leaves out general-purpose software used in
//! a healthcare setting (Article 25(2)), which Xmip is: whether an EHR
//! system built with it meets Annex II is for its manufacturer to say. What
//! the Quest probes is what an installation carrying health data shows of
//! the security and logging Annex II asks, and of the information on each
//! access a natural person has the right to (Article 9).
//!
//! Which Streams carry health data, and which field names the person, a
//! node's configuration does not say (open problem 452): each requirement
//! that needs it is a gap, closed today in the healthcare provider's
//! systems of record.

use std::time::Duration;

use report::outside::{ClosedOutside, PATIENT_OUTSIDE};
use report::{Action, Finding, Installation, Regulation, Requirement};
use report_safeguard::{Duty, Identified, Retained};

/// The EHDS.
#[derive(Clone, Copy, Debug)]
pub struct Ehds;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Identified {
        citation: "Annex II, point 3.1",
    },
    &Duty {
        name: "Professional rights checked",
        citation: "Annex II, point 3.1",
        says: "Xmip knows each operator by the certificate issued to them (ADR-0034) and grants \
               a role for a node; it holds nothing of a health professional's rights and \
               qualifications. Checking them is the healthcare provider's, outside Xmip.",
        action: "Check each health professional's rights and qualifications in the healthcare \
                 provider's own systems before they reach health data through Xmip.",
    },
    &AccessLogged,
    &ClosedOutside {
        name: "Access by origin and category",
        citation: "Annex II, point 3.4",
        says: "A role is granted for a node as a whole: who may read health data through Xmip, \
               and how long it is kept, does not differ by the data's origin or category.",
        action: "Place the flows carrying health data of each origin or category on nodes of \
                 their own, whose [operate] names only those whose work needs that data.",
    },
    &ClosedOutside {
        name: "A person told who accessed their data",
        citation: "Article 9(1) and (2)",
        says: "Xmip's audit names each Message and Stream read, who read it and when (ADR-0062, \
               ADR-0070), and keeps no index by person: which field of a Stream names the \
               person is not said in a node's configuration.",
        action: "Tell a person who accessed their health data, and when, from the healthcare \
                 provider's access logs, which name the person, with Xmip's audit matched to \
                 them by the Messages each names.",
    },
    &Retained {
        name: "Access information kept",
        citation: "Article 9(2)",
        // Three years, a leap day in them.
        at_least: Some(Duration::from_hours(1096 * 24)),
        asks: "Article 9(2) asks the information on each access to a person's electronic \
               health data available for at least three years after the access.",
        keep: "Keep each node's audit for at least three years, on storage the healthcare \
               provider protects.",
    },
];

impl Regulation for Ehds {
    fn name(&self) -> &'static str {
        "EHDS"
    }

    fn title(&self) -> &'static str {
        "Regulation (EU) 2025/327 on the European Health Data Space, EHDS"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

/// Each access logged with what Annex II, point 3.2, asks a record to
/// hold: the audit records the access, and names neither the person nor
/// the data's category and origin.
struct AccessLogged;

impl Requirement for AccessLogged {
    fn name(&self) -> &'static str {
        "Access logged"
    }

    fn citation(&self) -> &'static str {
        "Annex II, point 3.2"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(
            "Every Xmip program audits what it does, a command with the identity that gave it \
             and the time, each record chained to the one before it (ADR-0062, ADR-0070). No \
             record names the person whose health data was accessed, nor the data's category \
             and origin, as Annex II, point 3.2, asks: which Streams carry health data is not \
             said in a node's configuration.",
            report::kept::audit_storage(installation),
            vec![Action::outside(PATIENT_OUTSIDE)],
        )
    }
}

#[cfg(test)]
mod tests;
