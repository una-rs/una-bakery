use std::fmt::Display;

use crate::errors::PropertyValueError;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EmojiProperties {
    pub emoji: bool,
    pub emoji_presentation: bool,
    pub emoji_modifier: bool,
    pub emoji_modifier_base: bool,
    pub emoji_component: bool,
    pub extended_pictographic: bool,
}

impl EmojiProperties {
    pub fn set(&mut self, property: EmojiProperty, value: bool) {
        match property {
            EmojiProperty::Emoji => self.emoji = value,
            EmojiProperty::EmojiPresentation => self.emoji_presentation = value,
            EmojiProperty::EmojiModifier => self.emoji_modifier = value,
            EmojiProperty::EmojiModifierBase => self.emoji_modifier_base = value,
            EmojiProperty::EmojiComponent => self.emoji_component = value,
            EmojiProperty::ExtendedPictographic => self.extended_pictographic = value,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum EmojiProperty {
    Emoji,
    EmojiPresentation,
    EmojiModifier,
    EmojiModifierBase,
    EmojiComponent,
    ExtendedPictographic,
}

impl TryFrom<&str> for EmojiProperty {
    type Error = PropertyValueError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let result = match value {
            "Emoji" => Self::Emoji,
            "Emoji_Presentation" => Self::EmojiPresentation,
            "Emoji_Modifier" => Self::EmojiModifier,
            "Emoji_Modifier_Base" => Self::EmojiModifierBase,
            "Emoji_Component" => Self::EmojiComponent,
            "Extended_Pictographic" => Self::ExtendedPictographic,
            _ => return Err(PropertyValueError::new("Emoji property", value))
        };

        Ok(result)
    }
}

impl Display for EmojiProperty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            EmojiProperty::Emoji => "Emoji",
            EmojiProperty::EmojiPresentation => "Emoji_Presentation",
            EmojiProperty::EmojiModifier => "Emoji_Modifier",
            EmojiProperty::EmojiModifierBase => "Emoji_Modifier_Base",
            EmojiProperty::EmojiComponent => "Emoji_Component",
            EmojiProperty::ExtendedPictographic => "Extended_Pictographic",
        };

        write!(f, "{}", value) 
    }
}
