// Browser-only effects. Rust owns all campaign state, transitions and rendering.
const $ = (s) => document.querySelector(s);
const root = $("#root"),
	preview = $("#preview"),
	notice = $("#notice");
const enc = new TextEncoder(),
	dec = new TextDecoder();
let wasm,
	timer,
	previous,
	session = 0;
const urls = new Set();
const delay = (ms) => new Promise((done) => setTimeout(done, ms));
function send(command, index = 0, value = "") {
	const data = enc.encode(command + "\n" + value);
	if (data.length > 32768) throw new Error("Masukan terlalu panjang.");
	new Uint8Array(wasm.memory.buffer, wasm.input(), data.length).set(data);
	const ptr = wasm.dispatch(data.length, index);
	return dec.decode(new Uint8Array(wasm.memory.buffer, ptr, wasm.length()));
}
function toast(text) {
	clearTimeout(timer);
	notice.className = text ? "toast" : "";
	notice.textContent = text;
	if (text) timer = setTimeout(() => toast(""), 2800);
}
function syncHeader() {
	const header = document.querySelector("header");
	if (header) header.classList.toggle("scrolled", window.scrollY > 24);
}
function menu(open) {
	const nav = $("#nav");
	const trigger = $("[data-menu]");
	if (!nav || !trigger) return;
	nav.classList.toggle("open", open);
	trigger.setAttribute("aria-expanded", String(open));
	trigger.setAttribute("aria-label", open ? "Tutup menu" : "Menu");
	document.body.classList.toggle("nav-open", open);
}
function render(command, index = 0, value = "") {
	const old = document.activeElement,
		wasOpen = $("#modal");
	const saved = old?.selectionStart,
		oldId = old?.id;
	const locator = (el) =>
		el?.dataset?.group !== undefined
			? '[data-group="' + el.dataset.group + '"]'
			: el?.id
				? "#" + el.id
				: el?.dataset?.cmd
					? '[data-cmd="' +
						el.dataset.cmd +
						'"]' +
						(el.dataset.i ? '[data-i="' + el.dataset.i + '"]' : "")
					: null;
	const focus = locator(old);
	if (!wasOpen && old?.closest("button")) previous = focus;
	const response = send(command, index, value),
		line = response.indexOf("\n"),
		second = response.indexOf("\n", line + 1);
	const page = response.slice(0, line),
		kept = new Set(response.slice(line + 1, second).split(" "));
	for (const url of urls)
		if (!kept.has(url)) {
			URL.revokeObjectURL(url);
			urls.delete(url);
		}
	const moved = page !== (location.hash.slice(1) || "beranda");
	if (moved) history.pushState(null, "", "#" + page);
	if (command === "route" || moved || command === "reset") {
		toast("");
		preview.close();
	}
	if (command === "reset") session++;
	const y = scrollY;
	root.innerHTML = response.slice(second + 1);
	syncHeader();
	for (const img of root.querySelectorAll("img[data-file]")) {
		const key = img.dataset.file;
		if (key.startsWith("blob:")) img.src = key;
		else if (bundle[key]) img.src = bundle[key];
	}
	const modal = $("#modal");
	if (modal) {
		modal.addEventListener("cancel", (e) => {
			e.preventDefault();
			render("close");
		});
		modal.showModal();
	} else if (
		moved ||
		command === "route" ||
		command === "submit" ||
		command === "reopen"
	) {
		if (location.hash) document.getElementById(page)?.scrollIntoView();
		if (page === "dasbor" || page === "admin") {
			window.scrollTo(0, 0);
			$("#konten").focus({ preventScroll: true });
		}
	} else {
		const selector = wasOpen ? previous : focus;
		const node = selector ? $(selector) : null;
		node?.focus({ preventScroll: true });
		if (oldId === "search" && saved != null)
			node?.setSelectionRange(saved, saved);
		window.scrollTo(0, y);
	}
}
async function choose(i, files) {
	if (
		!files.length ||
		!$('[data-slot="' + i + '"]') ||
		$('[data-slot="' + i + '"] progress')
	)
		return;
	if (files.length !== 1) {
		render("error", i, "Pilih satu gambar per grup.");
		return;
	}
	const file = files[0],
		epoch = session;
	let url;
	render("progress", i, "10");
	try {
		const bytes = new Uint8Array(await file.slice(0, 24).arrayBuffer());
		const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join(
			"",
		);
		const error = send(
			"check",
			Math.min(file.size, 0xffffffff),
			file.type + "\n" + hex + "\n" + file.name,
		);
		if (error) throw new Error(error);
		url = URL.createObjectURL(file);
		const img = new Image();
		img.src = url;
		await img.decode();
		if (img.naturalWidth * img.naturalHeight > 20000000)
			throw new Error("Batas demo 20 megapiksel.");
		for (const n of [40, 75, 100]) {
			await delay(105);
			if (session !== epoch) return;
			render("progress", i, String(n));
		}
		urls.add(url);
		render("file", i, url + "\n" + file.name);
		url = null;
	} catch (err) {
		if (epoch === session)
			render(
				"error",
				i,
				err.name === "Error"
					? err.message
					: "Gambar tidak dapat dibaca. Pilih gambar lain.",
			);
	} finally {
		if (url) URL.revokeObjectURL(url);
	}
}
document.addEventListener("click", async (e) => {
	const b = e.target.closest("button");
	if (!b) {
		if (
			e.target.closest("[data-nav-close]") ||
			e.target.closest("#nav a") ||
			($("#nav.open") && !e.target.closest("header"))
		)
			menu(false);
		return;
	}
	const d = b.dataset;
	if ("dismiss" in d) return preview.close();
	if ("skip" in d) return $("#konten").focus();
	if ("top" in d) return window.scrollTo({ top: 0, behavior: "smooth" });
	if ("menu" in d) {
		menu(!$("#nav")?.classList.contains("open"));
		return;
	}
	if ("docPick" in d) {
		$("#docInput")?.click();
		return;
	}
	if ("docRun" in d) {
		const epoch = session;
		for (const pct of [18, 46, 74, 96]) {
			if (session !== epoch) return;
			render("doc_progress", 0, String(pct));
			await delay(260);
		}
		if (session !== epoch) return;
		render("doc_done");
		toast("Simulasi cek Turnitin selesai.");
		return;
	}
	if ("report" in d) {
		const [name, sim, net, pub, stu, cid] = d.report.split("|");
		const text = [
			"JOKI.IN - Ringkasan Simulasi Bansos Turnitin",
			"Klaim: " + (cid || "XMS-105"),
			"Dokumen: " + name,
			"Skor kemiripan: " + sim + "%",
			"Sumber internet: " + net + "%",
			"Publikasi akademik: " + pub + "%",
			"Arsip mahasiswa: " + stu + "%",
			"Catatan: Hasil simulasi lokal.",
		].join("\n");
		const url = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
		const a = document.createElement("a");
		a.href = url;
		a.download = "ringkasan-bansos-turnitin.txt";
		a.click();
		setTimeout(() => URL.revokeObjectURL(url), 1000);
		toast("Ringkasan demo diunduh.");
		return;
	}
	if ("pick" in d) {
		$('[data-input="' + d.pick + '"]').click();
		return;
	}
	if ("zoom" in d) {
		preview.querySelector("h2").textContent = "Bukti grup " + d.zoom;
		preview.querySelector("img").src = b.querySelector("img").src;
		preview.showModal();
		return;
	}
	if ("copy" in d) {
		const input = $("#link");
		try {
			await navigator.clipboard.writeText(input.value);
			toast("Tautan contoh disalin.");
		} catch {
			input.select();
			toast("Tautan dipilih. Gunakan perintah Salin.");
		}
		return;
	}
	if ("enter" in d) {
		const fail = $("#fail").checked;
		b.disabled = true;
		b.textContent = "Sedang masuk…";
		b.classList.add("skeleton");
		await delay(420);
		if (b.isConnected) render("enter", Number(fail));
		return;
	}
	if (d.cmd) {
		render(d.cmd, Number(d.i || 0), $("#note")?.value ?? d.value ?? "");
		if (d.cmd === "decide") toast("Keputusan demo disimpan.");
	}
});
document.addEventListener("change", (e) => {
	const t = e.target;
	if (t.id === "filter") render("filter", 0, t.value);
	if ("group" in t.dataset)
		render("group", Number(t.dataset.group), t.checked ? "1" : "0");
	if ("input" in t.dataset)
		choose(Number(t.dataset.input), Array.from(t.files));
	if (t.id === "docInput" && t.files?.length) {
		const f = t.files[0];
		if (f.size > 20 * 1024 * 1024) {
			render("doc_error", 0, "Ukuran dokumen demo maksimal 20 MB.");
			return;
		}
		const sizeLabel =
			f.size >= 1024 * 1024
				? (f.size / (1024 * 1024)).toFixed(1).replace(".", ",") + " MB"
				: Math.max(1, Math.round(f.size / 1024)) + " KB";
		render("doc_file", 0, f.name + "\n" + sizeLabel);
	}
	if ("docOpt" in t.dataset)
		render("doc_opt", Number(t.dataset.docOpt), t.checked ? "1" : "0");
});
document.addEventListener("input", (e) => {
	const t = e.target;
	if (t.id === "search") render("query", 0, t.value.slice(0, 256));
	if (t.id === "note") $('[data-cmd="reject"]').disabled = !t.value.trim();
});
for (const key of ["dragover", "dragleave", "drop"])
	document.addEventListener(key, (e) => {
		const docZone = e.target.closest("[data-doc-drop]");
		if (docZone) {
			if (key !== "dragleave") e.preventDefault();
			docZone.classList.toggle("over", key === "dragover");
			if (key === "drop" && e.dataTransfer.files?.length) {
				const f = e.dataTransfer.files[0];
				if (f.size > 20 * 1024 * 1024) {
					render("doc_error", 0, "Ukuran dokumen demo maksimal 20 MB.");
					return;
				}
				const sizeLabel =
					f.size >= 1024 * 1024
						? (f.size / (1024 * 1024)).toFixed(1).replace(".", ",") + " MB"
						: Math.max(1, Math.round(f.size / 1024)) + " KB";
				render("doc_file", 0, f.name + "\n" + sizeLabel);
			}
			return;
		}
		const slot = e.target.closest(".slot");
		if (key !== "dragleave") e.preventDefault();
		if (!slot) return;
		slot.classList.toggle("over", key === "dragover");
		if (key === "drop")
			choose(Number(slot.dataset.slot), Array.from(e.dataTransfer.files));
	});
document.addEventListener("keydown", (e) => {
	if (e.key === "Escape" && $("#nav.open") && !$("dialog[open]")) {
		menu(false);
		$("[data-menu]")?.focus();
	}
});
window.addEventListener("scroll", syncHeader, { passive: true });
function finishIntro() {
	const splash = $("#introSplash");
	if (!splash || splash.dataset.closed) return;
	splash.dataset.closed = "1";
	splash.classList.add("is-done");
	setTimeout(() => splash.remove(), 380);
}
const splashEl = $("#introSplash");
if (splashEl) {
	const reduced = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
	const introTimer = setTimeout(finishIntro, reduced ? 400 : 5000);
	$("#introSkip")?.addEventListener("click", () => {
		clearTimeout(introTimer);
		finishIntro();
	});
}
function navigate() {
	render("route", 0, location.hash.slice(1, 128));
}
try {
	const bytes = Uint8Array.from(atob(binary), (c) => c.charCodeAt(0));
	const { instance } = await WebAssembly.instantiate(bytes);
	wasm = instance.exports;
	navigate();
	window.addEventListener("hashchange", navigate);
} catch {
	root.textContent =
		"Modul Rust belum termuat. Gunakan browser terbaru dengan WebAssembly aktif, lalu muat ulang.";
}
