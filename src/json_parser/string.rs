#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]

enum StringParseState {
    #[default]
    BeforeOpenQuotes,
    BeforeCharacterBlock,
        AfterBackslash,
        AfterBackslashU,
        
    BeforeEndQuotes,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringParseError {
    NoOpeningQuote,

}

pub fn parse_string(string: String) -> Result<String, StringParseError> {
    let parse_state = StringParseState::default();

    for character in string.chars() {
        match parse_state {
            StringParseState::BeforeOpenQuotes => {
                if character != '\"' {
                    return Err(StringParseError::NoOpeningQuote);
                }

                parse_state = StringParseState::
            }
            StringParseState::BeforeEndQuotes => todo!(),
            StringParseState::End => todo!(),
        }
    }

    return Ok("".to_owned());
}
