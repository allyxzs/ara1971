use ara1971::grafico::grafico_svg;
use ara1971::nucleo::{demo_input, parse_input, plan_ferment, FermentInput};
use ara1971::web::PAGE;
use std::io::{BufRead, BufReader, Read, Write};

fn input(drink: &str, vol: f64, sugar: f64, temp: f64, days: f64) -> FermentInput {
    FermentInput { drink: drink.into(), volume_l: vol, sugar_g_per_l: sugar, temp_c: temp, days }
}

#[test]
fn demo_kombucha() {
    let r = plan_ferment(&demo_input()).unwrap();
    assert_eq!(r.sugar_total_g, 140.0);
    assert_eq!(r.starter_ml, 200.0);
    assert_eq!(r.ready_min_days, 5.0);
    assert_eq!(r.ready_max_days, 9.0);
    assert_eq!(r.progress_pct, 98.5);
    assert_eq!(r.target_ph, 3.2);
    assert_eq!(r.status, "ready");
    assert!(r.warnings.iter().any(|w| w == "residual_alcohol"));
    assert!(r.warnings.iter().any(|w| w == "pressure_bottle"));
}

#[test]
fn kefirs_and_tepache() {
    let milk = plan_ferment(&input("milk_kefir", 1.0, 0.0, 22.0, 1.0)).unwrap();
    assert_eq!(milk.starter_ml, 50.0);
    assert!(milk.warnings.iter().any(|w| w == "milk_allergen"));
    assert!(!milk.warnings.iter().any(|w| w == "sugar_low"));
    let tep = plan_ferment(&input("tepache", 3.0, 30.0, 30.0, 1.0)).unwrap();
    assert!(tep.warnings.iter().any(|w| w == "sugar_low"));
    assert!(tep.warnings.iter().any(|w| w == "temp_high"));
    assert_eq!(tep.status, "ready"); // warm room: ready from day 1
}

#[test]
fn cold_room_slows_down() {
    let warm = plan_ferment(&input("kombucha", 2.0, 70.0, 24.0, 6.0)).unwrap();
    let cold = plan_ferment(&input("kombucha", 2.0, 70.0, 12.0, 6.0)).unwrap();
    assert!(cold.ready_min_days > warm.ready_min_days);
    assert!(cold.warnings.iter().any(|w| w == "temp_low"));
    let over = plan_ferment(&input("water_kefir", 1.0, 60.0, 24.0, 9.0)).unwrap();
    assert_eq!(over.status, "over");
}

#[test]
fn validation_and_parse() {
    assert!(plan_ferment(&input("kvass", 1.0, 50.0, 22.0, 2.0)).is_err());
    assert!(plan_ferment(&input("kombucha", 0.0, 70.0, 22.0, 2.0)).is_err());
    assert!(plan_ferment(&input("kombucha", 1.0, 70.0, 50.0, 2.0)).is_err());
    let parsed = parse_input("{\"drink\": \"tepache\", \"volume_l\": 3, \"sugar_g_per_l\": 50, \"temp_c\": 24, \"days\": 3}").unwrap();
    assert_eq!(plan_ferment(&parsed).unwrap().sugar_total_g, 150.0);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

fn i18n_keys(segment: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                if bytes[j] == '\\' { j += 1; }
                if j < bytes.len() { s.push(bytes[j]); j += 1; }
            }
            let mut k = j + 1;
            while k < bytes.len() && bytes[k] == ' ' { k += 1; }
            if k < bytes.len() && bytes[k] == ':' { keys.push(s); }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn page_i18n_parity() {
    let raw = PAGE.split("var I18N=").nth(1).unwrap().split(";\nvar FIELDS").next().unwrap();
    let en = raw.split("\"en\": {").nth(1).unwrap().split("}, \"pt\"").next().unwrap();
    let pt = raw.split("\"pt\": {").nth(1).unwrap().split("}, \"es\"").next().unwrap();
    let es = raw.split("\"es\": {").nth(1).unwrap().split("}}").next().unwrap();
    let (mut a, mut b, mut c) = (i18n_keys(en), i18n_keys(pt), i18n_keys(es));
    a.sort(); b.sort(); c.sort();
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert!(PAGE.contains("localStorage"));
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(lab), "{}", lab);
    }
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, name)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
    }
}

#[test]
fn server_health_and_demo() {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ara1971"))
        .arg("serve")
        .env("ARA_PORT", "0")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    let get = |path: &str| -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", path).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    };
    let health = get("/api/health");
    assert!(health.contains("\"ok\":true"), "{}", health);
    assert!(health.contains("\"agente\":\"ara1971\""), "{}", health);
    let demo = get("/api/demo");
    assert!(demo.contains("\"kombucha\""), "{}", demo);
    let _ = child.kill();
}
