use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Deserialize, Debug, Serialize, Clone, PartialEq, Eq)]
pub enum Answer {
    A,
    B,
    C,
    D,
}

impl PartialEq<char> for Answer {
    fn eq(&self, other: &char) -> bool {
        Answer::try_from(other).is_ok_and(|x| x == *self)
    }
}

impl TryFrom<char> for Answer {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value.to_ascii_uppercase() {
            'A' => Ok(Answer::A),
            'B' => Ok(Answer::B),
            'C' => Ok(Answer::C),
            'D' => Ok(Answer::D),
            _ => Err("Answer must be A, B, C or D"),
        }
    }
}

impl TryFrom<&char> for Answer {
    type Error = &'static str;

    fn try_from(c: &char) -> Result<Self, Self::Error> {
        Answer::try_from(*c)
    }
}

impl TryFrom<&str> for Answer {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = value.trim();
        match value.len() {
            // if the length is one, we can just grab the first byte, which implements Into<char>
            1 => Answer::try_from(value.as_bytes()[0] as char), // or use char::from()
            _ => Err("Answer must be a single character"),
        }
    }
}

impl TryFrom<String> for Answer {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Answer::try_from(value.as_str())
    }
}

#[derive(Default, Debug, Serialize)]
pub struct AppState {
    pub submissions: Mutex<Vec<TestSubmission>>,
}

// todo: implement as a vec of Answers, and add preventDefault() + custom POST to the frontend to post a list instead
#[derive(Deserialize, Debug, Serialize, Clone)]
pub struct TestSubmission {
    pub username: String,
    pub q1: Answer,
    pub q2: Answer,
    pub q3: Answer,
    pub q4: Answer,
    pub q5: Answer,
}
