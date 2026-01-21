use crate::rc_api::{Profile, ProfileSearchParams};
use base64::Engine;
use phonenumber::PhoneNumber;
use reqwest::blocking::Client;
use std::fs::File;
use std::io::{self, Write};
use std::time::Instant;

pub mod rc_api;

/// Normalize a phone number to a nice human-readable format
/// US numbers: (718) 769-2654
/// International: +44 20 7946 0958
/// Falls back to the original string if parsing fails
fn normalize_phone(phone: &str) -> String {
    // Try parsing with US as default country (most RC folks are US-based)
    if let Ok(parsed) = phonenumber::parse(Some(phonenumber::country::Id::US), phone) {
        return format_phone(&parsed);
    }

    // Try parsing without country hint (for numbers with country code)
    if let Ok(parsed) = phonenumber::parse(None, phone) {
        return format_phone(&parsed);
    }

    // Fall back to original
    phone.to_string()
}

fn format_phone(phone: &PhoneNumber) -> String {
    // Use national format for US numbers: (718) 769-2654
    // Use international format for others: +44 20 7946 0958
    if phone.country().id() == Some(phonenumber::country::Id::US) {
        phone
            .format()
            .mode(phonenumber::Mode::National)
            .to_string()
    } else {
        phone
            .format()
            .mode(phonenumber::Mode::International)
            .to_string()
    }
}

const SPINNER: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

struct Progress {
    start_time: Instant,
    spinner_idx: usize,
}

impl Progress {
    fn new() -> Self {
        Self {
            start_time: Instant::now(),
            spinner_idx: 0,
        }
    }

    fn elapsed(&self) -> String {
        let secs = self.start_time.elapsed().as_secs();
        if secs < 60 {
            format!("{}s", secs)
        } else {
            format!("{}m {}s", secs / 60, secs % 60)
        }
    }

    fn spinner(&mut self) -> char {
        let c = SPINNER[self.spinner_idx];
        self.spinner_idx = (self.spinner_idx + 1) % SPINNER.len();
        c
    }

    fn print_status(&mut self, msg: &str) {
        eprint!("\r\x1b[K\x1b[36m{}\x1b[0m {} \x1b[90m({})\x1b[0m", self.spinner(), msg, self.elapsed());
        let _ = io::stderr().flush();
    }

    fn print_success(&self, msg: &str) {
        eprintln!("\r\x1b[K\x1b[32m✓\x1b[0m {} \x1b[90m({})\x1b[0m", msg, self.elapsed());
    }

    fn print_error(&self, msg: &str) {
        eprintln!("\r\x1b[K\x1b[31m✗\x1b[0m {}", msg);
    }

    fn print_info(&self, msg: &str) {
        eprintln!("\r\x1b[K\x1b[90m  {}\x1b[0m", msg);
    }
}

fn escape_vcard(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

fn download_image_as_base64(client: &Client, url: &str) -> Option<(String, String)> {
    let response = client.get(url).send().ok()?;
    if !response.status().is_success() {
        return None;
    }

    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("image/jpeg")
        .to_string();

    let image_type = if content_type.contains("png") {
        "PNG"
    } else if content_type.contains("gif") {
        "GIF"
    } else {
        "JPEG"
    };

    let bytes = response.bytes().ok()?;
    let base64_data = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Some((image_type.to_string(), base64_data))
}

fn profile_to_vcard(
    profile: &Profile,
    http_client: &Client,
    progress: &mut Progress,
    idx: usize,
    total: usize,
) -> String {
    progress.print_status(&format!(
        "Processing {}/{}: {} (downloading photo...)",
        idx + 1,
        total,
        profile.name
    ));

    let mut vcard = String::new();
    let mut item_num = 1;

    vcard.push_str("BEGIN:VCARD\n");
    vcard.push_str("VERSION:3.0\n");

    // Full name (required)
    vcard.push_str(&format!("FN:{}\n", escape_vcard(&profile.name)));

    // Structured name
    vcard.push_str(&format!(
        "N:{};{};;;\n",
        escape_vcard(&profile.last_name),
        escape_vcard(&profile.first_name)
    ));

    // Email
    if !profile.email.is_empty() {
        vcard.push_str(&format!(
            "item{}.EMAIL;TYPE=INTERNET:{}\n",
            item_num, profile.email
        ));
        vcard.push_str(&format!("item{}.X-ABLabel:\n", item_num));
        item_num += 1;
    }

    // Phone number (normalized to E.164 format)
    if let Some(ref phone) = profile.phone_number {
        if !phone.is_empty() {
            let normalized = normalize_phone(phone);
            vcard.push_str(&format!("item{}.TEL:{}\n", item_num, normalized));
            vcard.push_str(&format!("item{}.X-ABLabel:mobile\n", item_num));
            item_num += 1;
        }
    }

    // Organization and title
    if let Some(ref company) = profile.company {
        let role = profile.employer_role.as_deref().unwrap_or("");
        if !role.is_empty() {
            vcard.push_str(&format!(
                "ORG:{};{}\n",
                escape_vcard(&company.name),
                escape_vcard(role)
            ));
            vcard.push_str(&format!("TITLE:{}\n", escape_vcard(role)));
        } else {
            vcard.push_str(&format!("ORG:{}\n", escape_vcard(&company.name)));
        }
    }

    // Personal website URL
    if let Some(ref site_url) = profile.personal_site_url {
        if !site_url.is_empty() {
            vcard.push_str(&format!(
                "item{}.URL:{}\n",
                item_num,
                site_url.replace(':', "\\:")
            ));
            vcard.push_str(&format!("item{}.X-ABLabel:website\n", item_num));
            item_num += 1;
        }
    }

    // GitHub
    if let Some(ref github) = profile.github {
        if !github.is_empty() {
            vcard.push_str(&format!(
                "item{}.URL:https\\://github.com/{}\n",
                item_num, github
            ));
            vcard.push_str(&format!("item{}.X-ABLabel:GitHub\n", item_num));
            item_num += 1;
        }
    }

    // Twitter
    if let Some(ref twitter) = profile.twitter {
        if !twitter.is_empty() {
            vcard.push_str(&format!(
                "item{}.URL:https\\://twitter.com/{}\n",
                item_num, twitter
            ));
            vcard.push_str(&format!("item{}.X-ABLabel:Twitter\n", item_num));
            item_num += 1;
        }
    }

    // LinkedIn
    if let Some(ref linkedin) = profile.linkedin {
        if !linkedin.is_empty() {
            let linkedin_url = if linkedin.starts_with("http") {
                linkedin.replace(':', "\\:")
            } else {
                format!("https\\://linkedin.com/in/{}", linkedin)
            };
            vcard.push_str(&format!("item{}.URL:{}\n", item_num, linkedin_url));
            vcard.push_str(&format!("item{}.X-ABLabel:LinkedIn\n", item_num));
            item_num += 1;
        }
    }

    // RC Profile URL
    vcard.push_str(&format!(
        "item{}.URL:https\\://www.recurse.com/directory/{}\n",
        item_num, profile.slug
    ));
    vcard.push_str(&format!("item{}.X-ABLabel:Recurse Center\n", item_num));
    let _item_num = item_num + 1;

    // Download and embed photo as base64
    if !profile.image_path.is_empty() && !profile.image_path.contains("missing") {
        let photo_url = if profile.image_path.starts_with("http") {
            profile.image_path.clone()
        } else {
            format!("https://www.recurse.com{}", profile.image_path)
        };

        if let Some((image_type, base64_data)) = download_image_as_base64(http_client, &photo_url) {
            let mut photo_line = format!("PHOTO;ENCODING=b;TYPE={}:", image_type);
            for (i, chunk) in base64_data.as_bytes().chunks(75).enumerate() {
                if i == 0 {
                    photo_line.push_str(std::str::from_utf8(chunk).unwrap());
                    photo_line.push('\n');
                } else {
                    photo_line.push(' ');
                    photo_line.push_str(std::str::from_utf8(chunk).unwrap());
                    photo_line.push('\n');
                }
            }
            vcard.push_str(&photo_line);
        }
    }

    // Batch info as CATEGORIES
    let batch_info: Vec<String> = profile
        .stints
        .iter()
        .filter_map(|stint| {
            stint.batch.as_ref().map(|b| {
                format!(
                    "Recurse {}",
                    b.short_name.clone().unwrap_or(b.name.clone())
                )
            })
        })
        .collect();

    if !batch_info.is_empty() {
        let mut categories = vec!["Recurser".to_string()];
        categories.extend(batch_info);
        vcard.push_str(&format!("CATEGORIES:{}\n", categories.join(",")));
    }

    // Pronouns in note
    if let Some(ref pronouns) = profile.pronouns {
        if !pronouns.is_empty() {
            vcard.push_str(&format!("NOTE:Pronouns: {}\n", escape_vcard(pronouns)));
        }
    }

    // UID
    vcard.push_str(&format!("UID:recurser-{}\n", profile.id));

    vcard.push_str("END:VCARD\n");

    vcard
}

fn main() {
    dotenv::dotenv().ok();

    let mut progress = Progress::new();
    let mut all_vcards = String::new();
    let mut total_count = 0;
    let mut photo_count = 0;
    let mut batch_count = 0;

    eprintln!("\n\x1b[1m🔄 RC VCF Generator\x1b[0m\n");

    progress.print_status("Initializing API client...");

    let auth = rc_api::Authentication::Bearer(
        std::env::var("RECURSE_PAT").expect("RECURSE_PAT environment variable not set"),
    );
    let client = rc_api::RcApiClient::with_auth(auth).expect("Failed to create API client");

    let http_client = Client::builder()
        .user_agent("rc-vcf/0.1.0")
        .build()
        .expect("Failed to create HTTP client");

    progress.print_success("API client initialized");

    let mut offset = 0;
    let limit = 50;

    loop {
        batch_count += 1;
        progress.print_status(&format!(
            "Fetching batch {} (profiles {}-{})...",
            batch_count,
            offset,
            offset + limit
        ));

        let response = client.search_profiles(ProfileSearchParams {
            limit: Some(limit),
            offset: Some(offset),
            ..Default::default()
        });

        match response {
            Ok(profiles) => {
                if profiles.is_empty() {
                    progress.print_success(&format!(
                        "Fetched all {} profiles in {} batches",
                        total_count, batch_count - 1
                    ));
                    break;
                }

                let count = profiles.len();
                progress.print_success(&format!(
                    "Batch {}: fetched {} profiles",
                    batch_count, count
                ));

                for (i, profile) in profiles.iter().enumerate() {
                    let has_photo = !profile.image_path.is_empty()
                        && !profile.image_path.contains("missing");

                    let vcard = profile_to_vcard(
                        profile,
                        &http_client,
                        &mut progress,
                        total_count + i,
                        total_count + count,
                    );
                    all_vcards.push_str(&vcard);

                    if has_photo {
                        photo_count += 1;
                    }
                }

                total_count += count;
                offset += count as u32;
            }
            Err(e) => {
                progress.print_error(&format!("Error fetching batch {}: {}", batch_count, e));
                progress.print_info("Retrying in 5 seconds...");
                std::thread::sleep(std::time::Duration::from_secs(5));
                batch_count -= 1; // Don't count failed batch
            }
        }
    }

    progress.print_status("Writing VCF file...");

    let output_path = "recursers.vcf";
    let mut file = File::create(output_path).expect("Failed to create output file");
    file.write_all(all_vcards.as_bytes())
        .expect("Failed to write VCF data");

    progress.print_success(&format!("Wrote {} contacts to {}", total_count, output_path));

    // Summary
    eprintln!();
    eprintln!("\x1b[1m📊 Summary\x1b[0m");
    eprintln!("   \x1b[90m├─\x1b[0m Contacts: \x1b[1m{}\x1b[0m", total_count);
    eprintln!("   \x1b[90m├─\x1b[0m With photos: \x1b[1m{}\x1b[0m", photo_count);
    eprintln!(
        "   \x1b[90m├─\x1b[0m File size: \x1b[1m{:.1} MB\x1b[0m",
        all_vcards.len() as f64 / 1_000_000.0
    );
    eprintln!(
        "   \x1b[90m└─\x1b[0m Time: \x1b[1m{}\x1b[0m",
        progress.elapsed()
    );
    eprintln!();
}
