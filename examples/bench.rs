//! Offline workload for profiling: renders a long forum thread over and over and prints a
//! checksum of the Markdown, so a faster version can be shown to produce the same text.
//!
//!     cargo run --release --example bench -- 400
//!     cargo run --release --example bench -- 50 topic.json    # posts saved from /t/<id>.json

use std::hash::{DefaultHasher, Hash, Hasher};

use roblox_devforum_mcp::format::html_to_markdown;

fn post(i: usize) -> String {
    let mut html = format!(
        r##"<aside class="quote no-group" data-username="dev{i}"><div class="title"><div class="quote-controls"></div><img alt="" width="24" src="/a.png" class="avatar">dev{i}:</div><blockquote><p>Does &ldquo;SetAsync&rdquo; yield?</p></blockquote></aside>
<h2><a name="p-{i}" class="anchor" href="#p-{i}"></a>Key Takeaways {i}</h2>
<p>You can call <code>AssetService:SavePlaceAsync()</code> &amp; <strong>publish <em>the</em> place</strong>, see <a href="https://create.roblox.com/docs/{i}">the docs</a>.<br>It costs &lt; 1&nbsp;ms <img src="/s.png" title=":smile:" class="emoji" alt=":smile:"></p>
<div class="lightbox-wrapper"><a class="lightbox" href="/x.png"><img src="/x.png" alt="shot {i}" width="690"><div class="meta"><span>x.png</span></div></a></div>
<pre><code class="lang-lua">local store = game:GetService("DataStoreService")
if a &lt; b and c &gt; {i} then print("ok") end
</code></pre>
<table><thead><tr><th>Type</th><th>New asset</th></tr></thead><tbody><tr><td>Model</td><td><b>Yes</b></td></tr><tr><td>Mesh | Image</td><td>Studio only</td></tr></tbody></table>
<ul>"##
    );
    for n in 0..12 + i % 9 {
        html.push_str(&format!(
            "<li><p>Point {n}: the <b>server</b> keeps running until it empties, so <i>restart</i> it &mdash; or wait.</p></li>\n"
        ));
    }
    html.push_str("</ul>\n");
    for n in 0..i % 6 {
        html.push_str(&format!(
            "<p>Paragraph {n}. Replication is ordered per remote, but nothing orders two remotes against each other.</p>\n"
        ));
    }
    html
}

fn main() {
    let rounds: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(200);
    let saved: Vec<String> = std::env::args()
        .skip(2)
        .flat_map(|path| {
            let topic: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            let posts = topic["post_stream"]["posts"].as_array().cloned().unwrap_or_default();
            posts.iter().filter_map(|p| p["cooked"].as_str().map(str::to_string)).collect::<Vec<_>>()
        })
        .collect();
    let posts = if saved.is_empty() { (0..30).map(post).collect() } else { saved };
    let mut sum = DefaultHasher::new();
    let mut bytes = 0;
    for round in 0..rounds {
        for (i, html) in posts.iter().enumerate() {
            let text = html_to_markdown(html, (i + round) % 2 == 0);
            bytes += text.len();
            text.hash(&mut sum);
        }
    }
    println!("{bytes} bytes, checksum {:016x}", sum.finish());
}
