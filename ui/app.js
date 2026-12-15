/* Product UI logic. Talk to Rust with: const r = await invoke("command_name", { args }); */
(function () {
  "use strict";
  var invoke = window.__TAURI__ && window.__TAURI__.core ? window.__TAURI__.core.invoke : null;
  var $ = function (id) { return document.getElementById(id); };

  $("ai-setup").addEventListener("click", function () { window.Byok.open(); });

  $("file").addEventListener("change", function (e) {
    var files = e.target.files;
    if (!files || files.length === 0) return;
    if (!invoke) {
      $("output").textContent = "Open the installed app to run this.";
      return;
    }
    var fileArray = Array.from(files);
    var pdfFiles = fileArray.filter(function (f) { return f.name.toLowerCase().endsWith(".pdf"); });
    var imageFiles = fileArray.filter(function (f) { return f.name.toLowerCase().endsWith(".png") || f.name.toLowerCase().endsWith(".jpg") || f.name.toLowerCase().endsWith(".jpeg"); });
    var otherFiles = fileArray.filter(function (f) { return !(f.name.toLowerCase().endsWith(".pdf") || f.name.toLowerCase().endsWith(".png") || f.name.toLowerCase().endsWith(".jpg") || f.name.toLowerCase().endsWith(".jpeg")); });

    var results = [];

    if (pdfFiles.length > 0) {
      results.push({ type: "pdf", items: pdfFiles });
    }
    if (imageFiles.length > 0) {
      results.push({ type: "image", items: imageFiles });
    }
    if (otherFiles.length > 0) {
      results.push({ type: "unsupported", items: otherFiles });
    }

    function processResults() {
      if (results.length === 0) return;
      var item = results.shift();
      if (item.type === "unsupported") {
        var f = item.items[0];
        var reader = new FileReader();
        reader.onload = function (e) {
          $("output").textContent = "Unsupported format: " + f.name;
        };
        reader.readAsDataURL(f);
        processResults();
        return;
      }
      var reader = new FileReader();
      reader.onload = function (e) {
        var data = new Uint8Array(e.target.result);
        if (item.type === "pdf") {
          invoke("pdf_to_markdown", { input: data })
            .then(function (r) { $("output").textContent = r; processResults(); })
            .catch(function (e) { $("output").textContent = "Error: " + e; processResults(); });
        } else if (item.type === "image") {
          invoke("image_to_markdown", { input: data })
            .then(function (r) { $("output").textContent = r; processResults(); })
            .catch(function (e) { $("output").textContent = "Error: " + e; processResults(); });
        }
      };
      reader.readAsArrayBuffer(item.items[0]);
    }

    processResults();
  });
})();