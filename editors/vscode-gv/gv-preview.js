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
const { execFile, spawn } = require("child_process");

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

/** O fim da saída basta para o erro; a compilação inteira não precisa ficar na memória. */
const STDERR_MAX = 256 * 1024;

/** O que o cargo conta enquanto compila, e que não é parte de um erro. */
const CARGO_NOISE =
  /^\s*(?:Compiling|Checking|Building|Finished|Running|Blocking|Downloading|Downloaded|Updating|Locking|Adding|Fresh)\s/;

function withoutProgress(stderr) {
  return stderr
    .split(/[\r\n]+/)
    .filter((line) => !CARGO_NOISE.test(plain(line)))
    .join("\n");
}

/** `{ done, total }` do último `Building [==> ] 12/649: …` do trecho, ou `null`. */
function buildProgress(chunk) {
  const all = [...plain(chunk).matchAll(/Building \[[^\]]*\]\s+(\d+)\/(\d+)/g)];
  const last = all[all.length - 1];
  return last ? { done: Number(last[1]), total: Number(last[2]) } : null;
}

function elapsed(ms) {
  const s = Math.floor(ms / 1000);
  return s < 60 ? `${s} s` : `${Math.floor(s / 60)} min ${s % 60} s`;
}

/** Encerra a CLI e o que ela abriu: sozinha, ela deixaria o `cargo` compilando. */
function stop(child) {
  if (process.platform === "win32") {
    execFile("taskkill", ["/pid", String(child.pid), "/T", "/F"], () => {});
    return;
  }
  try {
    process.kill(-child.pid);
  } catch {
    child.kill();
  }
}

function errorText(error, stderr) {
  if (error.code === "ENOENT") {
    return (
      "Não achei o comando `glacier`. Instale com `cargo install glacier-cli`, " +
      "ou aponte `glacier.cliPath` nas configurações do usuário."
    );
  }
  return plain(withoutProgress(stderr)) || plain(error.message);
}

/**
 * A caixa do que foi desenhado: tudo que difere do fundo, lido no canto inferior direito.
 * `null` quando a imagem é uma cor só. Roda no painel (vai para lá por `toString`).
 */
function drawnBox(data, width, height) {
  const bg = (height * width - 1) * 4;
  let [left, top, right, bottom] = [width, height, -1, -1];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4;
      const diff =
        Math.abs(data[i] - data[bg]) + Math.abs(data[i + 1] - data[bg + 1]) + Math.abs(data[i + 2] - data[bg + 2]);
      if (diff <= 6) continue;
      if (x < left) left = x;
      if (x > right) right = x;
      if (y < top) top = y;
      if (y > bottom) bottom = y;
    }
  }
  return right < 0 ? null : { left, top, width: right - left + 1, height: bottom - top + 1 };
}

/** O que o arquivo pede do painel: recorte (componente sem tamanho escolhido) e avisos. */
function describe(file) {
  const source = fs.readFileSync(file, "utf8").replace(/^\s*\/\/.*$/gm, "");
  const component = /^component\b/m.test(source);
  const sample = file.replace(/\.gv$/, ".preview.json");
  let size = false;
  const hasSample = fs.existsSync(sample);
  if (hasSample) {
    try {
      size = "size" in JSON.parse(fs.readFileSync(sample, "utf8"));
    } catch {
      // Um JSON quebrado já é erro do `glacier preview`, com a linha.
    }
  }
  const hint =
    component && !hasSample && /\bprop\s*\(/.test(source)
      ? `As props estão com o valor padrão. Para preenchê-las, crie ${path.basename(sample)}: {"props": {"nome": "valor"}}`
      : "";
  return { crop: component && !size, hint };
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
  #dica { color: var(--vscode-descriptionForeground); }
  #dica:empty { display: none; }
  canvas { max-width: 100%; border: 1px solid var(--vscode-panel-border); }
  canvas.velha { opacity: 0.5; }
</style>
</head>
<body>
<label><input type="checkbox" id="rodar"> Rodar os scripts do app</label>
<p id="estado" role="status"></p>
<pre id="erro"></pre>
<canvas id="imagem" role="img" aria-label="Prévia" hidden></canvas>
<p id="dica"></p>
<script nonce="${nonce}">
  const el = (id) => document.getElementById(id);
  const vscode = acquireVsCodeApi();
  el("rodar").addEventListener("change", (e) => vscode.postMessage({ run: e.target.checked }));
  window.addEventListener("message", ({ data }) => {
    el("estado").textContent = data.status;
    el("erro").textContent = data.error || "";
    el("imagem").classList.toggle("velha", Boolean(data.error));
    if (data.image) draw(data);
  });
  const drawnBox = ${drawnBox};
  const MARGIN = 16;
  async function draw({ image, crop, hint }) {
    const img = new Image();
    img.src = image;
    await img.decode();
    const canvas = el("imagem");
    const size = (w, h) => { canvas.width = w; canvas.height = h; };
    const g = canvas.getContext("2d", { willReadFrequently: true });
    size(img.width, img.height);
    g.drawImage(img, 0, 0);
    const { data } = g.getImageData(0, 0, img.width, img.height);
    const box = drawnBox(data, img.width, img.height);
    if (box && crop) {
      const [red, green, blue] = data.slice(-4);
      size(box.width + 2 * MARGIN, box.height + 2 * MARGIN);
      g.fillStyle = "rgb(" + [red, green, blue].join(",") + ")";
      g.fillRect(0, 0, canvas.width, canvas.height);
      g.drawImage(img, box.left, box.top, box.width, box.height, MARGIN, MARGIN, box.width, box.height);
    }
    canvas.hidden = false;
    el("dica").textContent = [
      box ? "" : "O desenho saiu vazio. Se é o script que monta esta tela, marque Rodar os scripts do app.",
      hint,
    ].filter(Boolean).join(" ");
  }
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
    this.stopped = null;
    this.timer = null;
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
    const cli = vscode.workspace.getConfiguration("glacier").get("cliPath") || "glacier";
    const started = Date.now();
    let build = null;
    const tick = () => {
      const time = elapsed(Date.now() - started);
      this.post({
        status: build
          ? `Compilando o projeto: ${build.done} de ${build.total} (${time}). A primeira vez leva minutos; as próximas, segundos.`
          : `Desenhando… (${time})`,
      });
    };
    // Grupo próprio (`detached`), para o `stop` alcançar o cargo e o app.
    const child = spawn(cli, ["preview", file, "-o", this.out, ...(this.run ? ["--run"] : [])], {
      cwd: this.root,
      detached: process.platform !== "win32",
      stdio: ["ignore", "ignore", "pipe"],
      env: {
        ...process.env,
        NO_COLOR: "1",
        CARGO_TERM_COLOR: "never",
        // Fora de um terminal o cargo só mostra o andamento se mandarem.
        CARGO_TERM_PROGRESS_WHEN: "always",
        CARGO_TERM_PROGRESS_WIDTH: "100",
      },
    });
    let stderr = "";
    let ended = false;
    const end = (error) => {
      // Um `spawn` que falha pode emitir `error` e `close`.
      if (ended) return;
      ended = true;
      this.child = null;
      clearInterval(this.timer);
      if (!this.panel) return this.clean();
      // Morto pelo fechamento do painel, e o painel já reabriu: a próxima conta.
      if (file === this.file && this.stopped !== child) this.show(error, stderr, Date.now() - started);
      if (this.again) {
        this.again = false;
        this.refresh();
      }
    };
    child.on("error", end);
    child.on("close", (code) => end(code === 0 ? null : new Error(`glacier preview terminou com ${code}`)));
    this.child = child;
    child.stderr.on("data", (chunk) => {
      stderr = (stderr + chunk).slice(-STDERR_MAX);
      build = buildProgress(String(chunk)) || build;
    });
    tick();
    this.timer = setInterval(tick, 1000);
  }

  show(error, stderr, ms) {
    if (error) {
      this.post({ status: "A prévia falhou.", error: errorText(error, stderr) });
      return;
    }
    try {
      const image = `data:image/png;base64,${fs.readFileSync(this.out).toString("base64")}`;
      this.post({ status: `Atualizada em ${(ms / 1000).toFixed(1)} s. Salve para refazer.`, image, ...describe(this.file) });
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
    clearInterval(this.timer);
    if (this.child) {
      this.stopped = this.child;
      stop(this.child);
    } else this.clean();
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

module.exports = { register, drawnBox, describe, buildProgress, withoutProgress, affects, projectRoot, errorText, page };
