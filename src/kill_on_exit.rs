//! Faz o FFmpeg morrer junto com o programa, mesmo quando ele é encerrado à
//! força (Gerenciador de Tarefas) ou fecha por um erro: senão o FFmpeg
//! continuaria comprimindo sozinho, com a CPU a 100%.

use std::process::Child;

/// Coloca `child` no Job Object do programa, criado na primeira chamada e
/// nunca fechado: quando o programa termina, de qualquer jeito, o Windows
/// fecha o Job Object e encerra o FFmpeg. Fora do Windows não faz nada.
pub fn bind_to_program(child: &Child) {
    #[cfg(windows)]
    {
        static JOB: std::sync::OnceLock<Option<KillOnClose>> = std::sync::OnceLock::new();
        if let Some(job) = JOB.get_or_init(|| KillOnClose::new().ok()) {
            let _ = job.add(child);
        }
    }
    #[cfg(not(windows))]
    let _ = child;
}

/// Job Object do Windows com `KILL_ON_JOB_CLOSE`: quando ele é fechado, todos
/// os processos dentro dele são encerrados.
#[cfg(windows)]
pub struct KillOnClose(windows_sys::Win32::Foundation::HANDLE);

// Um Job Object pode ser usado de qualquer thread.
#[cfg(windows)]
unsafe impl Send for KillOnClose {}
#[cfg(windows)]
unsafe impl Sync for KillOnClose {}

#[cfg(windows)]
impl KillOnClose {
    pub fn new() -> std::io::Result<KillOnClose> {
        use windows_sys::Win32::System::JobObjects::{
            CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
            SetInformationJobObject,
        };
        // SAFETY: sem atributos nem nome; o retorno é conferido logo abaixo.
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = KillOnClose(handle);
        // SAFETY: estrutura C simples; zero é um valor válido para todos os campos.
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `info` vive até o fim da chamada e o tamanho é o dele.
        let ok = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const info).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }

    /// Coloca o processo `child` dentro do Job Object.
    pub fn add(&self, child: &Child) -> std::io::Result<()> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::AssignProcessToJobObject;
        // SAFETY: os dois handles são válidos enquanto `self` e `child` existem.
        let ok = unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle()) };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}

#[cfg(windows)]
impl Drop for KillOnClose {
    fn drop(&mut self) {
        // SAFETY: o handle foi criado por CreateJobObjectW e só é fechado aqui.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}
