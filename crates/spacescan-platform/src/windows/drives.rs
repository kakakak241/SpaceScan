use spacescan_core::model::DriveInfo;
use std::path::Path;

/// List fixed/removable drives visible to the user.
pub fn list_drives() -> Vec<DriveInfo> {
    let mut drives = Vec::new();
    for letter in b'A'..=b'Z' {
        let root = format!("{}:\\", letter as char);
        if !Path::new(&root).exists() {
            continue;
        }
        let fs = filesystem_label(&root);
        let (total, free) = volume_space(&root);
        drives.push(DriveInfo {
            letter: format!("{}:", letter as char),
            label: volume_label(&root),
            total_bytes: total,
            free_bytes: free,
            filesystem: fs.clone(),
            supports_mft: fs.eq_ignore_ascii_case("NTFS"),
        });
    }
    drives
}

fn volume_label(root: &str) -> String {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetVolumeInformationW;
    use windows::core::HSTRING;

    let path = HSTRING::from(root);
    unsafe {
        let mut name = [0u16; 256];
        let mut serial = 0u32;
        let mut max_component = 0u32;
        let mut flags = 0u32;
        let mut fs_name = [0u16; 256];
        let _ = GetVolumeInformationW(
            PCWSTR(path.as_ptr()),
            Some(&mut name),
            Some(&mut serial),
            Some(&mut max_component),
            Some(&mut flags),
            Some(&mut fs_name),
        );
        let label = String::from_utf16_lossy(
            &name
                .iter()
                .take_while(|&&c| c != 0)
                .copied()
                .collect::<Vec<_>>(),
        );
        if label.is_empty() {
            root.to_string()
        } else {
            label
        }
    }
}

fn filesystem_label(root: &str) -> String {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetVolumeInformationW;
    use windows::core::HSTRING;

    let path = HSTRING::from(root);
    unsafe {
        let mut fs_name = [0u16; 64];
        let _ = GetVolumeInformationW(
            PCWSTR(path.as_ptr()),
            None,
            None,
            None,
            None,
            Some(&mut fs_name),
        );
        String::from_utf16_lossy(
            &fs_name
                .iter()
                .take_while(|&&c| c != 0)
                .copied()
                .collect::<Vec<_>>(),
        )
    }
}

fn volume_space(root: &str) -> (u64, u64) {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::HSTRING;

    let path = HSTRING::from(root);
    unsafe {
        let mut free = 0u64;
        let mut total = 0u64;
        let _ = GetDiskFreeSpaceExW(
            PCWSTR(path.as_ptr()),
            None,
            Some(&mut total),
            Some(&mut free),
        );
        (total, free)
    }
}
