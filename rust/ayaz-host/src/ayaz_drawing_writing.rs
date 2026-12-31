use crate::ayaz_json::AyazJson;
use ayaz_language_service::{AyazBox, AyazChart};
use ayaz_lexer::{AyazBasic, AyazNumber};
use ayaz_runtime::{AyazAsk, AyazAsked, AyazPace, AyazStep};
use std::fmt::Debug;
use std::path::Path;

/// Writes what a drawing needs as JSON.
pub struct AyazDrawn;

impl AyazDrawn {
    /// Every script as boxes, and where the pages lie on this computer.
    pub fn project(charts: &[AyazChart], source: &Path) -> AyazJson {
        AyazJson::object([
            ("source", source.to_string_lossy().into_owned().into()),
            ("charts", AyazJson::list(charts.iter().map(Self::chart))),
        ])
    }

    /// One script.
    fn chart(own: &AyazChart) -> AyazJson {
        let trigger = own.trigger.as_ref().map(|(text, line)| {
            AyazJson::object([("text", text.as_str().into()), ("line", (*line).into())])
        });
        let beside = own.beside.iter().map(|own| {
            AyazJson::object([
                ("name", own.name.as_str().into()),
                ("script", own.script.as_str().into()),
                ("line", own.line.into()),
                ("task", own.is_task.into()),
            ])
        });
        AyazJson::object([
            ("name", own.name.as_str().into()),
            ("address", own.address.as_str().into()),
            ("file", (&*own.file).into()),
            ("line", own.line.into()),
            ("trigger", trigger.unwrap_or_default()),
            ("beside", AyazJson::list(beside)),
            ("do", Self::boxes(&own.work)),
            ("finally", Self::boxes(&own.finally)),
            ("ensure", Self::boxes(&own.ensure)),
        ])
    }

    /// Lines, one below the other, and the ways on from each of them.
    fn boxes(all: &[AyazBox]) -> AyazJson {
        AyazJson::list(all.iter().map(|own| {
            let ways = own.paths.iter().map(|path| {
                let boxes = Self::boxes(&path.boxes);
                AyazJson::object([("name", path.name.as_str().into()), ("boxes", boxes)])
            });
            AyazJson::object([
                ("kind", Self::small(own.kind)),
                ("text", own.text.as_str().into()),
                ("line", own.line.into()),
                ("inject", own.start.map(AyazJson::from).unwrap_or_default()),
                ("ways", AyazJson::list(ways)),
            ])
        }))
    }

    /// One step. What is not known is left out.
    pub fn step(step: &AyazStep) -> AyazJson {
        let mut own = AyazJson::object([
            ("run", Self::run(step.run)),
            ("script", step.script.as_str().into()),
            ("mark", Self::small(step.mark)),
            ("line", step.line.into()),
            ("now", Self::number(step.now)),
        ]);
        if let Some(text) = &step.text {
            own = own.with("text", text.as_str());
        }
        if let Some(who) = &step.who {
            own = own.with("who", who.as_str());
        }
        if let Some(until) = step.until {
            own = own.with("until", Self::number(until));
        }
        if let Some(parent) = step.parent {
            own = own.with("parent", Self::run(parent));
        }
        if let Some(result) = step.result {
            own = own.with("result", Self::small(result));
        }
        own
    }

    /// What every line listens for.
    pub fn asks(all: &[AyazAsked]) -> AyazJson {
        let all = all.iter().map(|own| {
            AyazJson::object([
                ("script", own.script.as_str().into()),
                ("run", own.run.map(Self::run).unwrap_or_default()),
                ("line", own.line.into()),
                ("asks", AyazJson::list(own.asks.iter().map(Self::ask))),
            ])
        });
        AyazJson::object([("asks", AyazJson::list(all))])
    }

    /// One of them.
    fn ask(own: &AyazAsk) -> AyazJson {
        let kind = match own.basic {
            None => "event",
            Some(AyazBasic::Number) => "number",
            Some(AyazBasic::Time) => "time",
            Some(_) => "question",
        };
        let ask = AyazJson::object([
            ("text", own.text.as_str().into()),
            ("kind", kind.into()),
            ("is", own.is.map(Self::number).unwrap_or_default()),
            ("needed", own.is_needed.into()),
            ("wants", own.wants.map(AyazJson::from).unwrap_or_default()),
        ]);
        match &own.who {
            Some(who) => ask.with("who", who.as_str()),
            None => ask,
        }
    }

    /// How the time of the scripts stands.
    pub fn pace(own: &AyazPace) -> AyazJson {
        let pace = AyazJson::object([
            ("held", own.is_held.into()),
            ("flows", own.flows.into()),
            ("steps", own.wants_step.into()),
            ("door", own.door.into()),
        ]);
        let Some((run, line)) = own.next else { return pace };
        pace.with("next", AyazJson::object([("run", Self::run(run)), ("line", line.into())]))
    }

    /// The name of something that can be chosen from a list, in small letters.
    pub fn small(own: impl Debug) -> AyazJson {
        format!("{own:?}").to_ascii_lowercase().into()
    }

    /// The number of a run.
    fn run(own: u64) -> AyazJson {
        AyazJson::Number(own as f64)
    }

    /// A number. The page counts less exactly than we do, and only shows it.
    pub fn number(own: AyazNumber) -> AyazJson {
        AyazJson::Number(own.to_float())
    }
}
