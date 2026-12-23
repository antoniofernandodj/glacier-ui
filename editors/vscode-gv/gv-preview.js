// A prévia de um `.gv` ao lado do editor: roda o `glacier preview` e mostra o PNG,
// refazendo quando um arquivo do projeto é salvo.
//
// O comando compila e executa o projeto (`cargo run`), então só roda numa pasta em que
// o usuário confia (Workspace Trust), e o caminho da CLI não pode vir das configurações
// da própria pasta (`scope: machine` no package.json).

const vscode = require("vscode");
const fs = require("fs");
const os = require("os");
const path = require("path");
const crypto = require("crypto");
const { execFile } = require("child_process");

const COMMAND = "glacier-view.preview";
/** O que, salvo, pode mudar o desenho. Um `.rs` também: o `cargo run` recompila. */
const RELEVANT = new Set([".gv", ".gss", ".luau", ".json", ".rs", ".toml"]);

/** O arquivo é do projeto que a prévia mostra e pode mudar o desenho? */
function affects(root, saved) {
  const rel = path.relative(root, saved);
  if (rel.startsWith("..") || path.isAbsolute(rel)) return false;
  if (/^(?:target|node_modules|\.git)(?:[\\/]|$)/.test(rel)) return false;
  return RELEVANT.has(path.extname(saved));
}

/** A pasta do `Cargo.toml` mais próximo acima de `file`, ou a do próprio arquivo. */
function projectRoot(file) {
  for (let dir = path.dirname(file); ; dir = path.dirname(dir)) {
    if (fs.existsSync(path.join(dir, "Cargo.toml"))) return dir;
    if (path.dirname(dir) === dir) return path.dirname(file);
  }
}

/** O texto de um erro sem as cores do terminal. */
function plain(text) {
  return text.replace(/\x1b\[[0-9;]*m/g, "").trim();
}

function errorText(error, stderr) {
  if (error.code === "ENOENT") {
    return (
      "Não achei o comando `glacier`. Instale com `cargo install glacier-cli`, " +
      "ou aponte `glacier.cliPath` nas configurações do usuário."
    );
  }
  return plain(stderr) || plain(error.message);
}

function page(webview) {
  const nonce = crypto.randomBytes(16).toString("hex");
  return `<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'nonce-${nonce}'; script-src 'nonce-${nonce}';">
<style nonce="${nonce}">
  body { padding: 12px; }
  label { cursor: pointer; }
  #estado { color: var(--vscode-descriptionForeground); min-height: 1.4em; margin: 0 0 8px; }
  #erro { color: var(--vscode-errorForeground); white-space: pre-wrap; font-family: var(--vscode-editor-font-family); }
  #erro:empty { display: none; }
  img { max-width: 100%; border: 1px solid var(--vscode-panel-border); }
  img:not([src]) { display: none; }
  img.velha { opacity: 0.5; }
</style>
</head>
<body>
<label><input type="checkbox" id="rodar"> Rodar os scripts do app</label>
<p id="estado" role="status"></p>
<pre id="erro"></pre>
<img id="imagem" alt="Prévia">
<script nonce="${nonce}">
  const el = (id) => document.getElementById(id);
  const vscode = acquireVsCodeApi();
  el("rodar").addEventListener("change", (e) => vscode.postMessage({ run: e.target.checked }));
  window.addEventListener("message", ({ data }) => {
    el("estado").textContent = data.status;
    el("erro").textContent = data.error || "";
    if (data.image) el("imagem").src = data.image;
    el("imagem").classList.toggle("velha", Boolean(data.error));
  });
</script>
</body>
</html>`;
}

class Preview {
  constructor() {
    this.panel = null;
    this.file = null;
    this.child = null;
    this.again = false;
    /** `--run`: desligado a cada painel novo, porque o código do app tem efeitos. */
    this.run = false;
    this.out = path.join(os.tmpdir(), `glacier-preview-${process.pid}-${crypto.randomBytes(6).toString("hex")}.png`);
  }

  open(file) {
    this.file = file;
    this.root = projectRoot(file);
    if (!this.panel) {
      const column = { viewColumn: vscode.ViewColumn.Beside, preserveFocus: true };
      this.panel = vscode.window.createWebviewPanel("glacier-preview", "Prévia", column, {
        enableScripts: true,
        localResourceRoots: [],
        // Sem isto a imagem some quando a aba da prévia fica escondida.
        retainContextWhenHidden: true,
      });
      this.run = false;
      this.panel.onDidDispose(() => this.closed());
      this.panel.webview.onDidReceiveMessage((m) => {
        this.run = m.run === true;
        this.refresh();
      });
      this.panel.webview.html = page(this.panel.webview);
    } else {
      this.panel.reveal(undefined, true);
    }
    this.panel.title = `Prévia: ${path.basename(file)}`;
    this.refresh();
  }

  saved(document) {
    if (this.panel && document.uri.scheme === "file" && affects(this.root, document.uri.fsPath)) {
      this.refresh();
    }
  }

  /** Uma execução por vez: o que for salvo durante uma vira só mais uma, no fim. */
  refresh() {
    if (this.child) {
      this.again = true;
      return;
    }
    const file = this.file;
    this.post({ status: "Desenhando… (na primeira vez, o projeto compila)" });
    const cli = vscode.workspace.getConfiguration("glacier").get("cliPath") || "glacier";
    const started = Date.now();
    this.child = execFile(
      cli,
      ["preview", file, "-o", this.out, ...(this.run ? ["--run"] : [])],
      { cwd: this.root, maxBuffer: 16 * 1024 * 1024, env: { ...process.env, NO_COLOR: "1" } },
      (error, _stdout, stderr) => {
        this.child = null;
        if (!this.panel) return this.clean();
        // Morto pelo fechamento do painel, e o painel já reabriu: a próxima conta.
        if (file === this.file && !(error && error.killed)) this.show(error, stderr, Date.now() - started);
        if (this.again) {
          this.again = false;
          this.refresh();
        }
      }
    );
  }

  show(error, stderr, ms) {
    if (error) {
      this.post({ status: "A prévia falhou.", error: errorText(error, stderr) });
      return;
    }
    try {
      const image = `data:image/png;base64,${fs.readFileSync(this.out).toString("base64")}`;
      this.post({ status: `Atualizada em ${(ms / 1000).toFixed(1)} s. Salve para refazer.`, image });
    } catch (e) {
      this.post({ status: "A prévia falhou.", error: String(e.message) });
    }
  }

  post(message) {
    if (this.panel) this.panel.webview.postMessage(message);
  }

  closed() {
    this.panel = null;
    this.again = false;
    if (this.child) this.child.kill();
    else this.clean();
  }

  clean() {
    fs.rm(this.out, { force: true }, () => {});
  }

  dispose() {
    if (this.panel) this.panel.dispose();
  }
}

/** Liga o comando e o salvamento. Devolve o que o `activate` deve descartar. */
function register() {
  const preview = new Preview();
  return [
    preview,
    vscode.workspace.onDidSaveTextDocument((document) => preview.saved(document)),
    vscode.commands.registerCommand(COMMAND, async (uri) => {
      const active = vscode.window.activeTextEditor && vscode.window.activeTextEditor.document;
      const target = uri instanceof vscode.Uri ? uri : active && active.uri;
      if (!target || target.scheme !== "file" || path.extname(target.fsPath) !== ".gv") {
        vscode.window.showInformationMessage("Abra um arquivo .gv para ver a prévia dele.");
        return;
      }
      if (!vscode.workspace.isTrusted) {
        vscode.window.showWarningMessage(
          "A prévia compila e executa o projeto, e esta pasta está no modo restrito."
        );
        return;
      }
      if (active && active.isDirty && active.uri.fsPath === target.fsPath) await active.save();
      preview.open(target.fsPath);
    }),
  ];
}

module.exports = { register, affects, projectRoot, errorText, page };
