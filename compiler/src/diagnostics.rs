// Source positions are Unicode scalar offsets. Studio converts them to UTF-16.
use std::fmt::Write;

// One insertion, deletion, substitution or adjacent transposition. Suppress
// guesses when more than one visible symbol is equally close.
pub fn suggestion<'a>(word: &str, names: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let a: Vec<_> = word.chars().take(65).collect();
    if !(2..=64).contains(&a.len()) {
        return None;
    }
    let mut best = None;
    for name in names {
        if name == word || name.contains(['#', '.']) {
            continue;
        }
        let b: Vec<_> = name.chars().take(66).collect();
        if a.len().abs_diff(b.len()) > 1 {
            continue;
        }
        let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
        let close = if a.len() == b.len() {
            i < a.len()
                && (a[i + 1..] == b[i + 1..]
                    || i + 1 < a.len()
                        && a[i] == b[i + 1]
                        && a[i + 1] == b[i]
                        && a[i + 2..] == b[i + 2..])
        } else if a.len() > b.len() {
            a[i + 1..] == b[i..]
        } else {
            a[i..] == b[i + 1..]
        };
        if close {
            if best.is_some_and(|old| old != name) {
                return None;
            }
            best = Some(name);
        }
    }
    best
}

fn category(m: &str) -> &'static str {
    if m.starts_with("Check for null") {
        return "E0205";
    }
    if m.starts_with("Неизвестное имя ") {
        return "E0101";
    }
    if m.starts_with("Неизвестная функция ") {
        return "E0102";
    }
    if m.starts_with("Неизвестный тип") {
        return "E0103";
    }
    if m.contains("нет поля ") || m.contains("нет метода ") {
        return "E0104";
    }
    if m.contains("уже объявлен") || m.contains("Повторная сигнатура")
    {
        return "E0105";
    }
    if m.contains("инициализирован") {
        return "E0201";
    }
    if m.starts_with("Нельзя изменить ") || m.contains("только для чтения")
    {
        return "E0202";
    }
    if m.contains("Нельзя преобразовать") || m.contains("тип bool") {
        return "E0203";
    }
    if m.starts_with("Неверные аргументы") || m.contains("Неоднозначный вызов")
    {
        return "E0204";
    }
    if m.contains("отступ") {
        return "E0301";
    }
    if m.starts_with("Ожидается") {
        return "E0302";
    }
    if m.contains("Неполный match") || m.contains("пути функции") {
        return "E0303";
    }
    if m.contains("Модуль ") || m.contains("импорт") || m.contains("Импорт ") {
        return "E0401";
    }
    if m.contains("Переполнение") || m.contains("Деление на ноль") {
        return "E0501";
    }
    "E0001"
}

fn help(code: &str, m: &str) -> &'static str {
    match code {
        "E0201" => "Присвойте значение на всех путях до чтения.",
        "E0202" => "Для изменяемого значения используйте var.",
        "E0203" if m.contains("тип bool") => "Используйте явное сравнение, например x != 0.",
        "E0301" => "Проверьте отступы блока и двоеточие в заголовке.",
        "E0303" if m.contains("match") => "Добавьте недостающие ветки или case _.",
        "E0401" if m.contains("не найден") => "Проверьте путь к файлу .cel и имя модуля.",
        _ => "",
    }
}

pub fn render(raw: &str, source: &str, analyze: bool) -> String {
    let mut rows = raw.lines();
    let header = rows.next().unwrap_or_default();
    let Some((pos, msg)) = header.split_once(": E0001 · ") else {
        return raw.into();
    };
    let mut loc = pos.rsplitn(3, ':');
    let Some(col) = loc.next().and_then(|s| s.parse::<usize>().ok()) else {
        return raw.into();
    };
    let Some(line) = loc.next().and_then(|s| s.parse::<usize>().ok()) else {
        return raw.into();
    };
    let path = loc.next().unwrap_or("");
    let category = category(msg);
    let mut hint = help(category, msg).to_owned();
    let mut replace = "";
    let mut width = 0;
    for row in rows {
        if let Some(w) = row.strip_prefix("@width\t") {
            width = w.parse().unwrap_or(0)
        }
        if let Some(s) = row.strip_prefix("@replace\t") {
            replace = s;
            hint = format!("Возможно, вы имели в виду {s}?")
        }
        if let Some(s) = row.strip_prefix("@note\t") {
            hint = s.into()
        }
    }
    let n = col.saturating_sub(1);
    let mut start = n.saturating_sub(width);
    let mut end = n;
    let mut replacement = replace;
    if let Some(name) = msg
        .strip_prefix("Неизвестное имя ")
        .or_else(|| msg.strip_prefix("Неизвестная функция "))
        .or_else(|| msg.strip_prefix("Неизвестный тип "))
        .or_else(|| msg.strip_prefix("Неверные аргументы функции "))
        .or_else(|| msg.split_once(" нет поля ").map(|(_, s)| s))
        .or_else(|| msg.strip_prefix("Нельзя изменить "))
        .or_else(|| msg.strip_suffix(" не инициализирована"))
    {
        let prefix: String = source.chars().take(n).collect();
        if prefix.trim_end().ends_with(name) {
            end = prefix.trim_end().chars().count();
            start = end.saturating_sub(name.chars().count());
        } else {
            replacement = ""
        }
    }
    if let Some(token) = msg
        .strip_prefix("Ожидается ")
        .filter(|t| matches!(*t, ":" | ")" | "]" | "}"))
    {
        replacement = token;
    }
    if analyze {
        return format!(
            "{line}:{col}: {category} · {msg}\n@detail\t{start}\t{end}\t{replacement}\t{hint}"
        );
    }
    let file = if path.is_empty() {
        String::new()
    } else {
        format!("{path}:")
    };
    let mut out = format!("{file}{line}:{}: {category} · {msg}", start + 1);
    if !source.is_empty() {
        let before = start.saturating_sub(75);
        let crop = if before > 0 { "…" } else { "" };
        let text: String = source.chars().skip(before).take(160).collect();
        let padding: String = text
            .chars()
            .take(start - before)
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();
        let w = line.to_string().len();
        write!(
            out,
            "\n {line} | {crop}{text}\n {:w$} | {}{padding}^{}",
            "",
            if before > 0 { " " } else { "" },
            "~".repeat(end.saturating_sub(start + 1).min(84))
        )
        .unwrap()
    }
    if !hint.is_empty() {
        write!(out, "\n  = {hint}").unwrap()
    }
    out
}
