use axum::response::Html;

pub async fn gett() -> Html<&'static str> {
    Html(r#"
    <!DOCTYPE html>
    <html lang="en">
    <head>
    <meta charset="UTF-8">
    <title>Rustybin</title>
    </head>
    <body>
    <h1>Rustybin Paste Upload</h1>
    <h2>All pastes get deleted at midnight UTC or when server has too many pastes.</h2>
    <form id="pasteForm">
    <textarea id="pasteText" rows="10" cols="50" placeholder="Enter your text here..."></textarea><br>
    <button type="submit">Upload</button>
    </form>

    <div id="result"></div>

    <script>
    document.getElementById('pasteForm').addEventListener('submit', async (e) => {
    e.preventDefault();
    const text = document.getElementById('pasteText').value;

    const response = await fetch('/paste', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ paste_data: text })
    });

    if (response.ok) {
        const id = await response.text();
    const link = `${window.location.origin}/paste/${id}`;
    document.getElementById('result').innerHTML = `<p>Paste created: <a href="${link}">${link}</a></p>`;
    } else {
        document.getElementById('result').innerText = `Failed to upload paste: HTTP ERROR: ${response.status}`;
    }
    });
    </script>
    </body>
    </html>
    "#)
}
