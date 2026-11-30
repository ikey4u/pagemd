(() => {
  "use strict";
  if (window.PagemdJson) {
    window.PagemdJson.init();
    return;
  }
  const GROUP = 100;
  const MATCH_LIMIT = 100000;
  const EXPAND_LIMIT = 20000;
  const PREVIEW_LINES = 400;
  const OBJ = 0, ARR = 1, STR = 2, NUM = 3, BOOL = 4, NUL = 5;
  const TYPES = ["object", "array", "string", "number", "boolean", "null"];
  const PATHS = {
    copy: '<rect width="14" height="14" x="8" y="8" rx="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>',
    hash: '<path d="M4 9h16M4 15h16M10 3 8 21M16 3l-2 18"/>',
    focus: '<path d="M3 7V5a2 2 0 0 1 2-2h2M17 3h2a2 2 0 0 1 2 2v2M21 17v2a2 2 0 0 1-2 2h-2M7 21H5a2 2 0 0 1-2-2v-2"/>',
  };
  const icon = (name) => `<svg class="ic" viewBox="0 0 24 24">${PATHS[name]}</svg>`;
  const button = (action, name, title) =>
    `<button class="icon" type="button" data-act="${action}" title="${title}" aria-label="${title}">${icon(name)}</button>`;
  const ESC = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };
  const esc = (text) => text.replace(/[&<>"]/g, (c) => ESC[c]);
  const groupSize = (len) => {
    if (len <= GROUP) return 0;
    let size = GROUP;
    while (Math.ceil(len / size) > GROUP) size *= 10;
    return size;
  };
  const count = (n) => n.toLocaleString("en-US");
  const compact = (n) =>
    n < 1e4 ? count(n) : n < 1e6 ? (n / 1e3).toFixed(1) + "K"
      : n < 1e9 ? (n / 1e6).toFixed(1) + "M" : (n / 1e9).toFixed(1) + "B";
  const bytes = (n) => {
    const units = ["B", "KB", "MB", "GB", "TB"];
    let unit = 0;
    while (n >= 1024 && unit < units.length - 1) { n /= 1024; unit++; }
    return unit ? `${n.toFixed(1)} ${units[unit]}` : `${n} B`;
  };
  const encoder = new TextEncoder();
  const identifier = /^[\p{L}_$][\p{L}\p{N}_$]*$/u;
  const decode = (raw) => {
    if (raw.indexOf("\\") < 0) return raw.slice(1, -1);
    try { return JSON.parse(raw); } catch { return raw.slice(1, -1); }
  };

  /// The same compact value index as the Rust `Document`, rebuilt in slices
  /// so the page stays responsive. The text was validated when rendered.
  class Index {
    constructor(text) {
      this.text = text;
      this.n = 0;
      this.cap = 1024;
      this.kind = new Uint8Array(this.cap);
      this.start = new Float64Array(this.cap);
      this.end = new Float64Array(this.cap);
      this.key = new Float64Array(this.cap);
      this.keyEnd = new Float64Array(this.cap);
      this.parent = new Uint32Array(this.cap);
      this.next = new Uint32Array(this.cap);
      this.len = new Uint32Array(this.cap);
      this.at = text.charCodeAt(0) === 0xfeff ? 1 : 0;
      this.stack = [];
      this.expectKey = false;
      this.pendingKey = -1;
      this.pendingKeyEnd = -1;
      this.children = new Map();
    }
    grow() {
      this.cap *= 2;
      for (const name of ["kind", "start", "end", "key", "keyEnd", "parent", "next", "len"]) {
        const old = this[name];
        this[name] = new old.constructor(this.cap);
        this[name].set(old);
      }
    }
    add(kind, start, end) {
      if (this.n === this.cap) this.grow();
      const id = this.n++;
      const top = this.stack.length ? this.stack[this.stack.length - 1] : -1;
      this.kind[id] = kind;
      this.start[id] = start;
      this.end[id] = end;
      this.key[id] = this.pendingKey;
      this.keyEnd[id] = this.pendingKeyEnd;
      this.parent[id] = top < 0 ? 0 : top;
      this.next[id] = id + 1;
      if (top >= 0) this.len[top]++;
      this.pendingKey = this.pendingKeyEnd = -1;
      return id;
    }
    /// Index until `deadline`; returns true when the whole text is indexed.
    scan(deadline) {
      const t = this.text, length = t.length;
      let i = this.at, steps = 0;
      while (i < length) {
        if ((++steps & 4095) === 0 && performance.now() > deadline) {
          this.at = i;
          return false;
        }
        const c = t.charCodeAt(i);
        if (c === 32 || c === 10 || c === 13 || c === 9 || c === 58) { i++; continue; }
        if (c === 44) {
          i++;
          this.expectKey = this.kind[this.stack[this.stack.length - 1]] === OBJ;
          continue;
        }
        if (c === 125 || c === 93) {
          const id = this.stack.pop();
          this.end[id] = i + 1;
          this.next[id] = this.n;
          i++;
          continue;
        }
        if (c === 34) {
          let j = i + 1;
          for (;;) {
            const d = t.charCodeAt(j);
            if (d === 34) break;
            j += d === 92 ? 2 : 1;
          }
          j++;
          if (this.expectKey) {
            this.pendingKey = i;
            this.pendingKeyEnd = j;
            this.expectKey = false;
          } else {
            this.add(STR, i, j);
          }
          i = j;
          continue;
        }
        if (c === 123 || c === 91) {
          this.stack.push(this.add(c === 123 ? OBJ : ARR, i, i));
          this.expectKey = c === 123;
          i++;
          continue;
        }
        let j = i + 1;
        while (j < length) {
          const d = t.charCodeAt(j);
          if (d === 44 || d === 125 || d === 93 || d === 32 || d === 10 || d === 13 || d === 9) break;
          j++;
        }
        this.add(c === 116 || c === 102 ? BOOL : c === 110 ? NUL : NUM, i, j);
        i = j;
      }
      this.at = i;
      return true;
    }
    raw(id) { return this.text.slice(this.start[id], this.end[id]); }
    rawKey(id) { return this.key[id] < 0 ? null : this.text.slice(this.key[id], this.keyEnd[id]); }
    keyText(id) { const raw = this.rawKey(id); return raw === null ? null : decode(raw); }
    isContainer(id) { return this.kind[id] <= ARR; }
    contains(ancestor, id) { return id >= ancestor && id < this.next[ancestor]; }
    childIds(id) {
      let ids = this.children.get(id);
      if (!ids) {
        ids = new Uint32Array(this.len[id]);
        for (let i = 0, c = id + 1; i < ids.length; i++, c = this.next[c]) ids[i] = c;
        if (this.children.size > 4096) this.children.clear();
        this.children.set(id, ids);
      }
      return ids;
    }
    indexOf(id) {
      const ids = this.childIds(this.parent[id]);
      let low = 0, high = ids.length - 1;
      while (low <= high) {
        const mid = (low + high) >> 1;
        if (ids[mid] === id) return mid;
        if (ids[mid] < id) low = mid + 1; else high = mid - 1;
      }
      return -1;
    }
    depth(id) { let d = 0; while (id !== 0) { id = this.parent[id]; d++; } return d; }
    segment(id) {
      const parent = this.parent[id];
      if (this.kind[parent] === OBJ) {
        const key = this.keyText(id);
        return identifier.test(key) ? `.${key}` : `[${this.rawKey(id)}]`;
      }
      return `[${this.indexOf(id)}]`;
    }
    path(id) {
      const parts = [];
      while (id !== 0) { parts.push(this.segment(id)); id = this.parent[id]; }
      return "$" + parts.reverse().join("");
    }
    child(id, key) {
      if (this.kind[id] !== OBJ) return -1;
      for (const c of this.childIds(id)) if (this.keyText(c) === key) return c;
      return -1;
    }
    resolve(path) {
      let rest = path.trim();
      if (rest[0] !== "$") return -1;
      rest = rest.slice(1);
      let id = 0;
      while (rest && id >= 0) {
        let m;
        if ((m = /^\.([^.[]+)/.exec(rest))) {
          id = this.child(id, m[1]);
        } else if ((m = /^\[("(?:[^"\\]|\\.)*")\]/.exec(rest))) {
          id = this.child(id, decode(m[1]));
        } else if ((m = /^\[\s*(\d+)\s*\]/.exec(rest))) {
          const index = Number(m[1]);
          id = this.kind[id] === ARR && index < this.len[id] ? this.childIds(id)[index] : -1;
        } else {
          return -1;
        }
        rest = rest.slice(m[0].length);
      }
      return id;
    }
    scalar(id) {
      const raw = this.text.slice(this.start[id], Math.min(this.end[id], this.start[id] + 241));
      if (raw.length <= 240) return raw;
      return raw.slice(0, 240) + (this.kind[id] === STR ? '…"' : "…");
    }
    summary(id, budget) {
      const object = this.kind[id] === OBJ;
      const [open, close] = object ? ["{", "}"] : ["[", "]"];
      if (!this.len[id]) return open + close;
      let text = open + " ", first = true;
      for (let c = id + 1, i = 0; i < this.len[id]; i++, c = this.next[c]) {
        const part = object ? this.keyText(c)
          : this.kind[c] === OBJ ? "{…}" : this.kind[c] === ARR ? "[…]" : this.scalar(c);
        if (text.length + (first ? 0 : 2) + part.length > budget) {
          text += first ? "…" : ", …";
          break;
        }
        text += (first ? "" : ", ") + part;
        first = false;
      }
      return text + " " + close;
    }
    badge(id) {
      const n = this.len[id];
      return this.kind[id] === OBJ ? (n === 1 ? "1 key" : `${count(n)} keys`) : count(n);
    }
    pretty(id) {
      const out = [];
      let lines = 0, complete = true;
      const write = (id, depth, prefix, suffix) => {
        if (lines >= PREVIEW_LINES) { complete = false; return; }
        const pad = "  ".repeat(depth);
        if (!this.isContainer(id) || !this.len[id]) {
          out.push(pad + prefix + (this.isContainer(id) ? (this.kind[id] === OBJ ? "{}" : "[]") : this.scalar(id)) + suffix);
          lines++;
          return;
        }
        const object = this.kind[id] === OBJ;
        out.push(pad + prefix + (object ? "{" : "["));
        lines++;
        const n = this.len[id];
        for (let c = id + 1, i = 0; i < n && complete; i++, c = this.next[c]) {
          write(c, depth + 1, object ? this.rawKey(c) + ": " : "", i + 1 < n ? "," : "");
        }
        if (!complete) return;
        out.push(pad + (object ? "}" : "]") + suffix);
        lines++;
      };
      write(id, 0, "", "");
      if (!complete) out.push("…");
      return out.join("\n");
    }
  }

  const entryKey = (e) => (e.range ? `r${e.parent}:${e.start}:${e.end}` : `n${e.id}`);

  class View {
    constructor(root) {
      this.el = root;
      root.dataset.ready = "1";
      this.tree = root.querySelector(".tree");
      this.inspector = root.querySelector(".inspector");
      this.crumbs = root.querySelector(".crumbs");
      this.input = root.querySelector(".search input");
      this.counter = root.querySelector(".search .count");
      this.bar = root.querySelector(".progress span");
      this.status = [...root.querySelectorAll(".status [data-status]")];
      this.items = new Map();
      this.matches = [];
      this.current = -1;
      this.query = "";
      this.searchToken = 0;
      this.selected = null;
      this.index = new Index(root.querySelector("textarea.data").value);
      this.began = performance.now();
      this.tree.innerHTML = '<div class="message">Indexing…</div>';
      this.bind();
      this.step();
    }
    step() {
      const done = this.index.scan(performance.now() + 24);
      this.bar.style.width = `${(this.index.at / Math.max(1, this.index.text.length)) * 100}%`;
      if (!done) {
        setTimeout(() => this.step(), 0);
        return;
      }
      this.elapsed = (performance.now() - this.began) / 1000;
      this.bar.parentElement.hidden = true;
      this.input.disabled = false;
      for (const b of this.el.querySelectorAll(".bar button")) b.disabled = false;
      this.setRoot(0);
    }
    bind() {
      this.el.addEventListener("click", (event) => {
        const control = event.target.closest("[data-act]");
        if (control && this.el.contains(control)) {
          event.stopPropagation();
          this.act(control.dataset.act, control);
          return;
        }
        const crumb = event.target.closest(".crumb[data-id]");
        if (crumb) {
          this.go(Number(crumb.dataset.id));
          return;
        }
        const row = event.target.closest(".row");
        if (!row || !this.tree.contains(row)) return;
        const item = row.parentElement;
        if (event.target.closest(".caret.c")) this.toggle(item);
        this.select(item, false);
        this.tree.focus({ preventScroll: true });
      });
      this.tree.addEventListener("dblclick", (event) => {
        const row = event.target.closest(".row");
        if (row && !event.target.closest(".caret,[data-act]")) this.toggle(row.parentElement);
      });
      this.tree.addEventListener("keydown", (event) => this.key(event));
      this.el.addEventListener("keydown", (event) => {
        if ((event.key === "f" && (event.metaKey || event.ctrlKey)) || (event.key === "/" && event.target === this.tree)) {
          event.preventDefault();
          this.input.focus();
          this.input.select();
        }
      });
      let timer = 0;
      this.input.addEventListener("input", () => {
        clearTimeout(timer);
        timer = setTimeout(() => this.search(this.input.value), 180);
      });
      this.input.addEventListener("keydown", (event) => {
        if (event.key === "Enter") {
          event.preventDefault();
          if (this.input.value !== this.query) this.search(this.input.value);
          else this.step_match(event.shiftKey ? -1 : 1);
        } else if (event.key === "Escape") {
          this.input.value = "";
          this.search("");
          this.tree.focus();
        }
      });
    }
    act(action, control) {
      const id = this.selected && !this.selected._e.range ? this.selected._e.id : 0;
      switch (action) {
        case "prev": return this.step_match(-1);
        case "next": return this.step_match(1);
        case "expand": return this.expandLevel();
        case "collapse": return this.setRoot(this.root);
        case "inspect":
          this.inspector.hidden = !this.inspector.hidden;
          control.classList.toggle("on", !this.inspector.hidden);
          return this.inspect();
        case "theme": {
          const dark = this.el.dataset.theme
            ? this.el.dataset.theme === "dark"
            : matchMedia("(prefers-color-scheme: dark)").matches;
          this.el.dataset.theme = dark ? "light" : "dark";
          return;
        }
        case "path": return this.copy(this.index.path(id));
        case "value": return this.copy(this.index.raw(id));
        case "focus": return this.setRoot(id);
      }
    }
    copy(text) {
      if (navigator.clipboard) navigator.clipboard.writeText(text).catch(() => {});
    }
    label(item) {
      const e = item._e, ix = this.index;
      if (e.range) return `<span class="k">[${e.start} … ${e.end - 1}]</span>`;
      if (item._label === "root") {
        const name = e.id === 0 ? "$" : ix.kind[ix.parent[e.id]] === OBJ ? ix.keyText(e.id) : `[${ix.indexOf(e.id)}]`;
        return `<span class="k">${this.mark(name)}</span>${e.id === 0 ? "" : '<span class="p">:</span>'}`;
      }
      if (item._label === "key") return `<span class="k">${this.mark(ix.keyText(e.id))}</span><span class="p">:</span>`;
      return `<span class="k idx">${item._label}</span><span class="p">:</span>`;
    }
    paint(item) {
      const e = item._e, ix = this.index;
      const row = item.firstElementChild;
      const expandable = e.range || (ix.isContainer(e.id) && ix.len[e.id] > 0);
      let html = `<span class="caret${expandable ? " c" : ""}"></span>` + this.label(item);
      if (!e.range) {
        const kind = ix.kind[e.id];
        if (kind <= ARR) {
          html += `<span class="sum">${esc(ix.summary(e.id, 72))}</span><span class="badge">${ix.badge(e.id)}</span>`;
        } else {
          const cls = ["", "", "s", "n", "b", "z"][kind];
          html += `<span class="v ${cls}">${this.mark(ix.scalar(e.id))}</span>`;
        }
        html += `<span class="acts">${button("path", "hash", "Copy path")}${button("value", "copy", "Copy value")}${kind <= ARR ? button("focus", "focus", "Open as root") : ""}</span>`;
      }
      row.innerHTML = html;
      row.classList.toggle("cur", !e.range && this.current >= 0 && this.matches[this.current] === e.id);
    }
    mark(text) {
      const q = this.query;
      if (!q || q[0] === "$") return esc(text);
      const lower = text.toLowerCase(), needle = q.toLowerCase();
      let out = "", from = 0, at;
      while ((at = lower.indexOf(needle, from)) >= 0) {
        out += esc(text.slice(from, at)) + "<mark>" + esc(text.slice(at, at + needle.length)) + "</mark>";
        from = at + needle.length;
      }
      return out + esc(text.slice(from));
    }
    item(entry, depth, label) {
      const item = document.createElement("div");
      item.className = entry.range ? "item range" : "item";
      item._e = entry;
      item._depth = depth;
      item._label = label;
      const row = document.createElement("div");
      row.className = "row";
      row.style.setProperty("--d", depth);
      item.append(row);
      this.paint(item);
      this.items.set(entryKey(entry), item);
      return item;
    }
    fill(target, parent, start, end, depth) {
      const ix = this.index, size = groupSize(end - start);
      if (size) {
        for (let from = start; from < end; from += size) {
          target.append(this.item({ range: true, parent, start: from, end: Math.min(from + size, end) }, depth));
        }
        return;
      }
      const ids = ix.childIds(parent), object = ix.kind[parent] === OBJ;
      for (let i = start; i < end; i++) target.append(this.item({ id: ids[i] }, depth, object ? "key" : i));
    }
    expandable(item) {
      const e = item._e;
      return e.range || (this.index.isContainer(e.id) && this.index.len[e.id] > 0);
    }
    expand(item) {
      if (item.classList.contains("open") || !this.expandable(item)) return 0;
      const e = item._e;
      const kids = document.createElement("div");
      kids.className = "kids";
      const fragment = document.createDocumentFragment();
      if (e.range) this.fill(fragment, e.parent, e.start, e.end, item._depth + 1);
      else this.fill(fragment, e.id, 0, this.index.len[e.id], item._depth + 1);
      const added = fragment.childNodes.length;
      kids.append(fragment);
      item.append(kids);
      item.classList.add("open");
      return added;
    }
    collapse(item) {
      const kids = item.querySelector(":scope > .kids");
      if (!kids) return;
      for (const child of kids.querySelectorAll(".item")) this.items.delete(entryKey(child._e));
      if (this.selected && kids.contains(this.selected)) this.select(item, false);
      kids.remove();
      item.classList.remove("open");
    }
    toggle(item) {
      if (item.classList.contains("open")) this.collapse(item); else this.expand(item);
    }
    expandLevel() {
      let added = 0;
      for (const item of [...this.items.values()]) {
        if (item.classList.contains("open") || !this.expandable(item)) continue;
        const e = item._e;
        const len = e.range ? e.end - e.start : this.index.len[e.id];
        const size = groupSize(len);
        if (added + (size ? Math.ceil(len / size) : len) > EXPAND_LIMIT) break;
        added += this.expand(item);
      }
    }
    setRoot(id) {
      this.root = id;
      this.items.clear();
      this.tree.textContent = "";
      const item = this.item({ id }, 0, "root");
      this.tree.append(item);
      this.expand(item);
      this.select(item, false);
      this.tree.scrollTop = 0;
    }
    reveal(id) {
      const ix = this.index;
      if (!ix.contains(this.root, id)) this.setRoot(0);
      const chain = [];
      for (let c = id; c !== this.root; c = ix.parent[c]) chain.push(c);
      let item = this.items.get(`n${this.root}`);
      for (const c of chain.reverse()) {
        const parent = ix.parent[c];
        this.expand(item);
        const index = ix.indexOf(c);
        let start = 0, end = ix.len[parent], size;
        while ((size = groupSize(end - start))) {
          const from = start + Math.floor((index - start) / size) * size;
          const to = Math.min(from + size, end);
          item = this.items.get(`r${parent}:${from}:${to}`);
          this.expand(item);
          start = from;
          end = to;
        }
        item = this.items.get(`n${c}`);
      }
      return item;
    }
    go(id) {
      const item = this.reveal(id);
      this.select(item, true);
    }
    select(item, center) {
      if (this.selected) this.selected.firstElementChild.classList.remove("sel");
      this.selected = item;
      const row = item.firstElementChild;
      row.classList.add("sel");
      if (center) row.scrollIntoView({ block: "center" });
      else row.scrollIntoView({ block: "nearest" });
      this.trail();
      this.inspect();
      this.updateStatus();
    }
    key(event) {
      const item = this.selected;
      if (!item) return;
      const rows = () => [...this.tree.querySelectorAll(".row")];
      const move = (delta) => {
        const list = rows(), at = list.indexOf(item.firstElementChild) + delta;
        if (at >= 0 && at < list.length) this.select(list[at].parentElement, false);
      };
      switch (event.key) {
        case "ArrowDown": move(1); break;
        case "ArrowUp": move(-1); break;
        case "ArrowRight":
          if (!item.classList.contains("open")) this.expand(item);
          else move(1);
          break;
        case "ArrowLeft":
          if (item.classList.contains("open")) this.collapse(item);
          else {
            const parent = item.parentElement.closest(".item");
            if (parent) this.select(parent, false);
          }
          break;
        case "Enter":
        case " ": this.toggle(item); break;
        case "Home": { const list = rows(); this.select(list[0].parentElement, false); break; }
        case "End": { const list = rows(); this.select(list[list.length - 1].parentElement, false); break; }
        default: return;
      }
      event.preventDefault();
    }
    trail() {
      const ix = this.index, e = this.selected._e;
      let id = e.range ? e.parent : e.id;
      const parts = [];
      while (id !== 0) {
        const segment = ix.segment(id);
        parts.push({ id, text: segment.startsWith(".") ? segment.slice(1) : segment, dot: segment.startsWith(".") });
        id = ix.parent[id];
      }
      parts.push({ id: 0, text: "$" });
      parts.reverse();
      if (e.range) parts.push({ text: `[${e.start} … ${e.end - 1}]` });
      this.crumbs.innerHTML = parts.map((p, i) =>
        (p.dot ? '<span class="div">.</span>' : "") +
        `<span class="crumb${i === parts.length - 1 ? " cur" : ""}"${p.id !== undefined && i < parts.length - 1 ? ` data-id="${p.id}"` : ""}>${esc(p.text)}</span>`).join("");
      this.crumbs.scrollLeft = this.crumbs.scrollWidth;
    }
    inspect() {
      if (this.inspector.hidden || !this.selected) return;
      const ix = this.index, e = this.selected._e;
      if (e.range) {
        this.inspector.innerHTML =
          `<div class="ins-head"><div class="path">${esc(ix.path(e.parent))}[${e.start} … ${e.end - 1}]</div></div>` +
          `<dl class="facts"><dt>Items</dt><dd>${count(e.end - e.start)}</dd><dt>Of</dt><dd>${count(ix.len[e.parent])}</dd></dl>`;
        return;
      }
      const id = e.id, kind = ix.kind[id];
      const size = ix.end[id] - ix.start[id];
      const facts = [["Type", `<span class="t-${TYPES[kind]}">${TYPES[kind]}</span>`]];
      if (kind === OBJ) facts.push(["Keys", count(ix.len[id])]);
      if (kind === ARR) facts.push(["Items", count(ix.len[id])]);
      if (kind === STR && size < 1 << 22) facts.push(["Length", count([...decode(ix.raw(id))].length)]);
      facts.push(["Size", size < 1 << 22 ? bytes(encoder.encode(ix.raw(id)).length) : `≈ ${bytes(size)}`]);
      facts.push(["Depth", count(ix.depth(id))]);
      facts.push(["Offset", count(ix.start[id])]);
      this.inspector.innerHTML =
        `<div class="ins-head"><div class="path">${esc(ix.path(id))}</div>${button("path", "hash", "Copy path")}</div>` +
        `<dl class="facts">${facts.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("")}</dl>` +
        `<div class="preview"><div class="preview-tools">${button("value", "copy", "Copy value")}</div><pre>${esc(ix.pretty(id))}</pre></div>`;
    }
    updateStatus() {
      const ix = this.index, e = this.selected ? this.selected._e : null;
      const [summary, depth, time] = this.status;
      summary.textContent = this.query
        ? `${count(this.matches.length)}${this.matches.length >= MATCH_LIMIT ? "+" : ""} matches`
        : `${compact(ix.n)} values`;
      depth.textContent = e && !e.range ? `Depth ${ix.depth(e.id)}` : "";
      time.textContent = `Indexed in ${this.elapsed.toFixed(2)} s`;
    }
    search(query) {
      const token = ++this.searchToken;
      this.query = query.trim();
      this.matches = [];
      this.current = -1;
      const ix = this.index, needle = this.query.toLowerCase();
      const finish = () => {
        this.counter.textContent = this.query ? (this.matches.length ? `1 / ${count(this.matches.length)}${this.matches.length >= MATCH_LIMIT ? "+" : ""}` : "0") : "";
        for (const item of this.items.values()) this.paint(item);
        if (this.matches.length) this.show(0);
        else this.updateStatus();
      };
      if (!this.query) return finish();
      if (this.query[0] === "$") {
        const id = ix.resolve(this.query);
        if (id >= 0) this.matches.push(id);
        return finish();
      }
      let id = 0;
      const slice = () => {
        if (token !== this.searchToken) return;
        const deadline = performance.now() + 24, t = ix.text;
        for (; id < ix.n && this.matches.length < MATCH_LIMIT; id++) {
          if ((id & 1023) === 0 && performance.now() > deadline) {
            this.counter.textContent = `${Math.round((id / ix.n) * 100)}%`;
            setTimeout(slice, 0);
            return;
          }
          let hit = ix.key[id] >= 0 && t.slice(ix.key[id] + 1, ix.keyEnd[id] - 1).toLowerCase().includes(needle);
          if (!hit && ix.kind[id] > ARR) {
            const quoted = ix.kind[id] === STR ? 1 : 0;
            hit = t.slice(ix.start[id] + quoted, ix.end[id] - quoted).toLowerCase().includes(needle);
          }
          if (hit) this.matches.push(id);
        }
        finish();
      };
      slice();
    }
    show(at) {
      const previous = this.current >= 0 ? this.items.get(`n${this.matches[this.current]}`) : null;
      this.current = at;
      if (previous) previous.firstElementChild.classList.remove("cur");
      const item = this.reveal(this.matches[at]);
      item.firstElementChild.classList.add("cur");
      this.counter.textContent = `${count(at + 1)} / ${count(this.matches.length)}${this.matches.length >= MATCH_LIMIT ? "+" : ""}`;
      this.select(item, true);
    }
    step_match(delta) {
      const n = this.matches.length;
      if (n) this.show((this.current + delta + n) % n);
    }
  }

  window.PagemdJson = {
    init() {
      for (const root of document.querySelectorAll(".pagemd-json:not([data-ready])")) new View(root);
    },
  };
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", () => window.PagemdJson.init());
  } else {
    window.PagemdJson.init();
  }
})();
