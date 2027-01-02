use crate::AyazAddress;
use crate::ayaz_sentence::AyazSentence;
use crate::ayaz_written_address::AyazWrittenAddress;
use ayaz_lexer::{
    AyazError, AyazLine, AyazMessage, AyazPlace, AyazVocabulary, ayaz_message, ayaz_phrase,
};

/// What a page brings from elsewhere: `use @house.@garden.pond.Fish` brings the `Fish` that lies in
/// `@house.@garden.pond`.
///
/// One line brings one name, so whoever reads the top of a page knows everything that comes from
/// outside. Whether there is such a fish, the analyzer asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyazUse {
    /// Where the address begins, for whoever has to say that nothing is there.
    pub place: AyazPlace,
    /// The package where it lies.
    pub address: AyazAddress,
    /// The name that is wanted.
    pub name: String,
}

impl AyazUse {
    /// Reads the whole line. `here` is the package of the page, to help somebody who has left the
    /// solution out; `main.ayaz` has none.
    pub fn read(
        line: &AyazLine,
        here: Option<&AyazAddress>,
        vocabulary: &AyazVocabulary,
    ) -> Result<Self, AyazError> {
        let mut sentence = AyazSentence::new(line, vocabulary);
        sentence.step();
        let place = &sentence.now().place;
        let written = AyazWrittenAddress::read(&mut sentence)?;
        let solution = Self::solution_of(&written, here).map_err(|said| place.error(said))?;
        sentence.close()?;
        let mut words = written.words.into_iter();
        let module = words.next().unwrap_or_default();
        let name = words.next_back();
        let address = AyazAddress { solution, module, folders: words.collect() };
        // A module is a whole room. Nobody can carry it away; he says what he wants out of it.
        let Some(name) = name else {
            return Err(place
                .error(ayaz_message!(2028; "Say what is wanted of {address}, such as \
                    {address}.Gate."; address)));
        };
        Ok(Self { place: place.clone(), address, name })
    }

    /// The solution, which is never left out. So there is one way only to write an address, and a
    /// page that moves to another solution does not find somebody else of the same name.
    fn solution_of(
        written: &AyazWrittenAddress,
        here: Option<&AyazAddress>,
    ) -> Result<String, AyazMessage> {
        written.solution.clone().ok_or_else(|| {
            let words = written.words.join(".");
            let whole = match here {
                Some(here) => format!(": @{}", here.solution).into(),
                None => ayaz_phrase!(", such as @castle.server"),
            };
            ayaz_message!(2029; "An address is whole, and here the solution is \
                missing{whole}.@{words}."; whole => whole, words)
        })
    }
}
