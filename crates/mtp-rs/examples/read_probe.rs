//! Read-only USB read check. Connect only the intended test device.
//! Scans at most 20 directories on the first storage and checks one file
//! against its declared length without logging device names or file contents.

use mtp_rs::{mtp::MtpDevice, ByteRange};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let device = MtpDevice::builder()
        .timeout(std::time::Duration::from_millis(500))
        .open_first()
        .await?;
    let storages = device.storages().await?;
    println!("storages {}", storages.len());
    let s = storages.first().ok_or("no storage")?;
    let mut q = vec![(None, 0)];
    for _ in 0..20 {
        let Some((parent, level)) = q.pop() else {
            break;
        };
        let entries = s.list_objects(parent).await?;
        println!("depth {level}, {} entries", entries.len());
        if let Some(f) = entries
            .iter()
            .find(|f| f.is_file() && (513..=1048576).contains(&f.size))
        {
            let mut d = s.download(f.handle, ByteRange::Full).await?;
            let mut len = 0;
            while let Some(chunk) = d.next_chunk().await {
                len += chunk?.len();
            }
            assert_eq!(len as u64, f.size);
            println!("verified {len} bytes");
            return Ok(());
        }
        if level < 2 {
            q.extend(
                entries
                    .iter()
                    .rev()
                    .filter(|f| f.is_folder())
                    .map(|f| (Some(f.handle), level + 1)),
            );
        }
    }
    Err("no test file".into())
}
