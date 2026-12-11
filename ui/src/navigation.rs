#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Page {
    Overview,
    Passkeys,
    Pin,
    Device,
    Oath,
    Otp,
    Firmware,
    Ssh,
    Pgp,
    Hsm,
    Admin,
}

impl Page {
    pub fn for_device(self, fido: bool) -> Self {
        match self {
            Self::Passkeys | Self::Pin | Self::Oath | Self::Otp | Self::Ssh if !fido => Self::Overview,
            _ => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Page;

    #[test]
    fn ccid_navigation_never_mounts_fido_pages() {
        for page in [Page::Passkeys, Page::Pin, Page::Oath, Page::Otp, Page::Ssh] {
            assert_eq!(page.for_device(false), Page::Overview);
            assert_eq!(page.for_device(true), page);
        }
        for page in [Page::Overview, Page::Device, Page::Pgp, Page::Hsm, Page::Firmware, Page::Admin] {
            assert_eq!(page.for_device(false), page);
            assert_eq!(page.for_device(true), page);
        }
    }
}
