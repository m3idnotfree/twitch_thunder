use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};

macro_rules! scopes {
    ($(
        $(#[$meta:meta])*
        $scope:ident => $name:literal,
    )*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum Scope {
            $(
                $(#[$meta])*
                $scope,
            )*
        }

        #[allow(deprecated)]
        impl Scope {
            pub const ALL: &[Scope] = &[$(Self::$scope),*];

            pub const fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$scope => $name,)*
                }
            }
        }

        #[allow(deprecated)]
        impl std::str::FromStr for Scope {
            type Err = ParseScopeError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $($name => Ok(Self::$scope),)*
                    _ => Err(ParseScopeError(s.to_string())),
                }
            }
        }
    };
}

scopes!(
    // Twitch API and EventSub scopes
    AnalyticsReadExtensions => "analytics:read:extensions",
    AnalyticsReadGames => "analytics:read:games",
    BitsRead => "bits:read",
    ChannelBot => "channel:bot",
    ChannelEditCommercial => "channel:edit:commercial",
    ChannelManageAds => "channel:manage:ads",
    ChannelManageBroadcast => "channel:manage:broadcast",
    ChannelManageClips => "channel:manage:clips",
    ChannelManageExtensions => "channel:manage:extensions",
    ChannelManageGuestStar => "channel:manage:guest_star",
    ChannelManageModerators => "channel:manage:moderators",
    ChannelManagePolls => "channel:manage:polls",
    ChannelManagePowerUps => "channel:manage:power_ups",
    ChannelManagePredictions => "channel:manage:predictions",
    ChannelManageRaids => "channel:manage:raids",
    ChannelManageRedemptions => "channel:manage:redemptions",
    ChannelManageSchedule => "channel:manage:schedule",
    ChannelManageVideos => "channel:manage:videos",
    ChannelManageVips => "channel:manage:vips",
    ChannelModerate => "channel:moderate",
    ChannelReadAds => "channel:read:ads",
    ChannelReadCharity => "channel:read:charity",
    ChannelReadEditors => "channel:read:editors",
    ChannelReadGoals => "channel:read:goals",
    ChannelReadGuestStar => "channel:read:guest_star",
    ChannelReadHypeTrain => "channel:read:hype_train",
    ChannelReadPolls => "channel:read:polls",
    ChannelReadPredictions => "channel:read:predictions",
    ChannelReadRedemptions => "channel:read:redemptions",
    ChannelReadStreamKey => "channel:read:stream_key",
    ChannelReadSubscriptions => "channel:read:subscriptions",
    ChannelReadVips => "channel:read:vips",
    ClipsEdit => "clips:edit",
    EditorManageClips => "editor:manage:clips",
    ModerationRead => "moderation:read",
    ModeratorManageAnnouncements => "moderator:manage:announcements",
    ModeratorManageAutomod => "moderator:manage:automod",
    ModeratorManageAutomodSettings => "moderator:manage:automod_settings",
    ModeratorManageBannedUsers => "moderator:manage:banned_users",
    ModeratorManageBlockedTerms => "moderator:manage:blocked_terms",
    ModeratorManageChatMessages => "moderator:manage:chat_messages",
    ModeratorManageChatSettings => "moderator:manage:chat_settings",
    ModeratorManageGuestStar => "moderator:manage:guest_star",
    ModeratorManageShieldMode => "moderator:manage:shield_mode",
    ModeratorManageShoutouts => "moderator:manage:shoutouts",
    ModeratorManageSuspiciousUsers => "moderator:manage:suspicious_users",
    ModeratorManageUnbanRequests => "moderator:manage:unban_requests",
    ModeratorManageWarnings => "moderator:manage:warnings",
    ModeratorReadAutomodSettings => "moderator:read:automod_settings",
    ModeratorReadBannedUsers => "moderator:read:banned_users",
    ModeratorReadBlockedTerms => "moderator:read:blocked_terms",
    ModeratorReadChatMessages => "moderator:read:chat_messages",
    ModeratorReadChatSettings => "moderator:read:chat_settings",
    ModeratorReadChatters => "moderator:read:chatters",
    ModeratorReadFollowers => "moderator:read:followers",
    ModeratorReadGuestStar => "moderator:read:guest_star",
    ModeratorReadModerators => "moderator:read:moderators",
    ModeratorReadShieldMode => "moderator:read:shield_mode",
    ModeratorReadShoutouts => "moderator:read:shoutouts",
    ModeratorReadSuspiciousUsers => "moderator:read:suspicious_users",
    ModeratorReadUnbanRequests => "moderator:read:unban_requests",
    ModeratorReadVips => "moderator:read:vips",
    ModeratorReadWarnings => "moderator:read:warnings",
    UserBot => "user:bot",
    UserEdit => "user:edit",
    UserEditBroadcast => "user:edit:broadcast",
    UserManageBlockedUsers => "user:manage:blocked_users",
    UserManageChatColor => "user:manage:chat_color",
    UserManageWhispers => "user:manage:whispers",
    UserReadBlockedUsers => "user:read:blocked_users",
    UserReadBroadcast => "user:read:broadcast",
    UserReadChat => "user:read:chat",
    UserReadEmail => "user:read:email",
    UserReadEmotes => "user:read:emotes",
    UserReadFollows => "user:read:follows",
    UserReadModeratedChannels => "user:read:moderated_channels",
    UserReadSubscriptions => "user:read:subscriptions",
    UserReadWhispers => "user:read:whispers",
    UserWriteChat => "user:write:chat",

    // IRC Chat Scopes
    ChatEdit => "chat:edit",
    ChatRead => "chat:read",

    #[deprecated]
    WhispersRead => "whispers:read",
);

impl Display for Scope {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.as_str())
    }
}

impl From<Scope> for String {
    fn from(value: Scope) -> Self {
        value.as_str().to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseScopeError(String);

impl ParseScopeError {
    pub fn input(&self) -> &str {
        &self.0
    }
}

impl Display for ParseScopeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "unknown scope: {:?}", self.0)
    }
}

impl StdError for ParseScopeError {}

impl AsRef<str> for Scope {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Scope {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Scope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::Scope;

    #[test]
    fn round_tip() {
        for &scope in Scope::ALL {
            assert_eq!(scope.as_str().parse::<Scope>().unwrap(), scope);
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize() {
        use serde::{
            Deserialize,
            de::{IntoDeserializer, value::Error},
        };

        let bit_read = IntoDeserializer::<Error>::into_deserializer("bits:read");
        assert_eq!(Scope::deserialize(bit_read).unwrap(), Scope::BitsRead);

        let unknown = IntoDeserializer::<Error>::into_deserializer("un:nown");
        assert!(Scope::deserialize(unknown).is_err());
    }
}
