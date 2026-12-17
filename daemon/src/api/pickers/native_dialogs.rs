#[cfg(windows)]
mod platform {
    use std::path::Path;

    use anyhow::{Context, Result};
    use windows::core::w;
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
    };

    use super::super::InstalledApp;

    struct ComStaGuard(bool);
    impl ComStaGuard {
        fn enter() -> Self {
            Self(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok())
        }
    }
    impl Drop for ComStaGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    pub fn pick_executable_dialog() -> Result<Option<InstalledApp>> {
        std::thread::spawn(|| {
            let _com = ComStaGuard::enter();
            let dialog: IFileOpenDialog =
                unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL) }
                    .context("creating FileOpenDialog")?;

            let spec = COMDLG_FILTERSPEC {
                pszName: w!("Windows Executables (*.exe)"),
                pszSpec: w!("*.exe"),
            };
            unsafe {
                dialog.SetFileTypes(&[spec])?;
                dialog.SetTitle(w!("Select Application Executable"))?;
            }
            let path_opt = show_dialog_and_read_path(&dialog)?;
            Ok(path_opt.map(|p| {
                let exe_name = Path::new(&p)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("app.exe")
                    .to_string();
                let name = exe_name.strip_suffix(".exe").unwrap_or(&exe_name).to_string();
                InstalledApp { name, exe_name, exe_path: p }
            }))
        })
        .join()
        .map_err(|_| anyhow::anyhow!("file picker thread panicked"))?
    }

    pub fn pick_folder_dialog() -> Result<Option<String>> {
        std::thread::spawn(|| {
            let _com = ComStaGuard::enter();
            let dialog: IFileOpenDialog =
                unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL) }
                    .context("creating folder FileOpenDialog")?;
            unsafe {
                let opts = dialog.GetOptions()?;
                dialog.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
                dialog.SetTitle(w!("Select Target Folder"))?;
            }
            show_dialog_and_read_path(&dialog)
        })
        .join()
        .map_err(|_| anyhow::anyhow!("folder picker thread panicked"))?
    }

    fn show_dialog_and_read_path(dialog: &IFileOpenDialog) -> Result<Option<String>> {
        let show_res = unsafe { dialog.Show(None) };
        if let Err(err) = show_res {
            if err.code() == ERROR_CANCELLED.into() {
                return Ok(None);
            }
            return Err(err.into());
        }
        let item = unsafe { dialog.GetResult()? };
        let pwstr = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH)? };
        let path_str = unsafe { pwstr.to_string()? };
        unsafe { CoTaskMemFree(Some(pwstr.0.cast())) };
        Ok(Some(path_str))
    }
}

#[cfg(not(windows))]
mod platform {
    use super::super::InstalledApp;

    pub fn pick_executable_dialog() -> anyhow::Result<Option<InstalledApp>> {
        Ok(None)
    }

    pub fn pick_folder_dialog() -> anyhow::Result<Option<String>> {
        Ok(None)
    }
}

pub use platform::{pick_executable_dialog, pick_folder_dialog};
