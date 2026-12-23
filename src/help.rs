//! Nội dung tab Help (F-05): phần "Sử dụng" → trước "Gỡ cài đặt" của README.md, nhúng lúc build.
//! Một nguồn duy nhất (AC-11.2): sửa README là Help đổi theo.

pub const README: &str = include_str!("../README.md");

const START: &str = "## Sử dụng";
const END: &str = "## Gỡ cài đặt";

/// Cắt phần hướng dẫn sử dụng và chuyển sang dạng viewer hiển thị được:
/// bỏ dòng neo HTML `<a id=…>`, khối mermaid thành một dòng "A → B → C".
pub fn help_markdown(readme: &str) -> String {
    let start = readme.find(START).unwrap_or(0);
    let end = readme[start..]
        .find(END)
        .map_or(readme.len(), |e| start + e);
    let mut out = String::new();
    let mut in_mermaid: Option<Vec<String>> = None;
    for line in readme[start..end].lines() {
        let t = line.trim();
        if let Some(nodes) = in_mermaid.as_mut() {
            if t.starts_with("```") {
                out.push_str(&format!("**{}**\n", nodes.join(" → ")));
                in_mermaid = None;
            } else {
                nodes.extend(mermaid_labels(t));
            }
            continue;
        }
        if t == "```mermaid" {
            in_mermaid = Some(Vec::new());
            continue;
        }
        if t.starts_with("<a id=") {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Nhãn trong `[…]` của một dòng mermaid, theo thứ tự.
fn mermaid_labels(line: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut rest = line;
    while let Some(a) = rest.find('[') {
        let Some(b) = rest[a..].find(']') else { break };
        v.push(rest[a + 1..a + b].to_string());
        rest = &rest[a + b + 1..];
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_US11_help_covers_required_sections() {
        let h = help_markdown(README);
        for need in [
            "## Sử dụng",
            "### Tab Core",
            "### Tùy chọn đầu ra",
            "%(title).120B",
            "### Hàng đợi: cú pháp dán nhiều link",
            "| video 720",
            "### Tab Hàng đợi",
            "### Tab Tải: phân tích link",
            "DevTools",
            "## Lỗi thường gặp",
        ] {
            assert!(h.contains(need), "Help thiếu: {need}");
        }
        assert!(!h.contains("## Cài đặt\n"), "không gồm phần cài đặt");
        assert!(!h.contains("## Gỡ cài đặt"));
    }

    #[test]
    fn test_US11_flow_summary_replaces_mermaid_and_anchors() {
        let h = help_markdown(README);
        assert!(!h.contains("```mermaid") && !h.contains("flowchart"));
        assert!(!h.contains("<a id="));
        assert!(h.contains("1. Tải core → 2. Chọn tùy chọn đầu ra → 3. Dán link, Phân tích → 4. Thêm vào hàng đợi, Bắt đầu"));
    }

    #[test]
    fn test_US11_slicing_and_labels_on_synthetic_input() {
        let md = "# T\n## Cài đặt\nx\n## Sử dụng\n```mermaid\nflowchart LR\n  A[Một] --> B[Hai] --> C[Ba]\n```\n<a id=\"k\"></a>\n### Mục\n## Gỡ cài đặt\ny\n";
        assert_eq!(
            help_markdown(md),
            "## Sử dụng\n**Một → Hai → Ba**\n### Mục\n"
        );
        assert_eq!(help_markdown("không có tiêu đề"), "không có tiêu đề\n");
    }
}
