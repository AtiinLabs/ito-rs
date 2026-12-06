//! Static optional capabilities, independent of export presence.
/// Feature mask advertised by a provider's `FEATURES` constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Features(u32);
impl Features {
    /// No optional capabilities.
    pub const NONE: Self = Self(0);
    /// Idempotent desired-state writes.
    pub const SYNC_PUSH: Self = Self(1);
    /// Remote state snapshots.
    pub const SYNC_PULL: Self = Self(2);
    /// User-selected server actions.
    pub const ACTIONS: Self = Self(4);
    /// Host-rendered management pages.
    pub const PAGES: Self = Self(8);
    /// A user-configured origin declaration.
    pub const USER_ORIGIN: Self = Self(16);
    /// Secret, multi-select and file action inputs. Requires [`Features::ACTIONS`].
    pub const ACTION_INPUTS: Self = Self(1 << 5);
    /// Actions that suspend for host-performed steps (file pick, transfer, share, OAuth,
    /// confirmation) and resume through `run_action_v1`. Requires [`Features::ACTIONS`].
    pub const ACTION_HOST_STEPS: Self = Self(1 << 6);
    /// `CategoriesChanged` pushes honour `managed_remote_ids`: only managed remote categories
    /// are added or removed. Requires [`Features::SYNC_PUSH`].
    pub const SYNC_CATEGORIES_SCOPED: Self = Self(1 << 7);
    /// Every bit this SDK defines with its manifest name, in bit order.
    pub const NAMED: [(&'static str, Self); 8] = [
        ("sync_push", Self::SYNC_PUSH),
        ("sync_pull", Self::SYNC_PULL),
        ("actions", Self::ACTIONS),
        ("pages", Self::PAGES),
        ("user_origin", Self::USER_ORIGIN),
        ("action_inputs", Self::ACTION_INPUTS),
        ("action_host_steps", Self::ACTION_HOST_STEPS),
        ("sync_categories_scoped", Self::SYNC_CATEGORIES_SCOPED),
    ];
    /// Combines capabilities in a constant expression.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    /// Preserves future capability bits.
    pub const fn from_bits_retain(bits: u32) -> Self {
        Self(bits)
    }
    /// Returns the static export's bit pattern.
    pub const fn bits(self) -> u32 {
        self.0
    }
    /// Whether every bit in `other` is set.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
