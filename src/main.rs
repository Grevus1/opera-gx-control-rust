use sysinfo::System;
use std::{thread, time};

#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::{
    OpenProcess, SetPriorityClass, PROCESS_SET_INFORMATION, 
    IDLE_PRIORITY_CLASS
};
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::CloseHandle;

#[cfg(target_os = "windows")]
fn set_low_priority(pid: sysinfo::Pid) {
    unsafe {
        let pid_u32 = usize::from(pid) as u32;
        if let Ok(handle) = OpenProcess(PROCESS_SET_INFORMATION, false, pid_u32) {
            let _ = SetPriorityClass(handle, IDLE_PRIORITY_CLASS);
            let _ = CloseHandle(handle);
        }
    }
}

fn main() {
    let mut sys = System::new_all();
    // List of game executables to detect
    // Note: On Windows, process names usually end with .exe
    let game_executables = vec!["steam.exe", "csgo.exe", "dota2.exe", "valorant.exe"];
    
    // List of "bloat" processes to kill when a game is detected
    // BE CAREFUL with what you put here!
    let bloat_processes = vec!["notepad.exe", "calculator.exe"]; 

    println!("Starting Game Booster CLI...");
    println!("Monitoring for games: {:?}", game_executables);

    loop {
        // Refresh system information
        sys.refresh_all();

        let mut game_running = false;
        
        // Check if any game is running
        for process in sys.processes().values() {
            if game_executables.contains(&process.name()) {
                game_running = true;
                println!("Game detected: {}", process.name());
                break;
            }
        }

        if game_running {
            println!("Game mode active!");

            // Check RAM usage
            let total_memory = sys.total_memory();
            let used_memory = sys.used_memory();
            // sysinfo returns memory in KB usually, but ratio is unitless
            let memory_percentage = (used_memory as f64 / total_memory as f64) * 100.0;

            println!("RAM Usage: {:.2}%", memory_percentage);

            if memory_percentage > 90.0 {
                println!("ALERT: RAM usage is CRITICAL! Close background apps.");
            }

            // Lower priority of bloat processes
            for (pid, process) in sys.processes() {
                if bloat_processes.contains(&process.name()) {
                    println!("Lowering priority of bloat process: {} (PID: {})", process.name(), pid);
                    #[cfg(target_os = "windows")]
                    set_low_priority(*pid);
                }
            }
        } else {
            // Optional: Logic to restore state if needed, or just log
            // println!("No game detected. System normal.");
        }

        // Sleep for 5 seconds before next check
        thread::sleep(time::Duration::from_secs(5));
    }
}
