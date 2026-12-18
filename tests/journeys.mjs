import { chromium } from "playwright";
import assert from "node:assert/strict";

const browser = await chromium.launch({
	executablePath: process.env.CHROMIUM_PATH || undefined,
});
const url = process.env.TEST_URL || "http://127.0.0.1:7933/";
console.log("Chromium", browser.version());
const errors = [];
const requests = [];
async function run(width) {
	const p = await browser.newPage({
		viewport: { width, height: 844 },
		reducedMotion: "reduce",
		permissions: ["clipboard-read", "clipboard-write"],
	});
	p.setDefaultTimeout(5500);
	p.on("pageerror", (e) => errors.push(e.message));
	p.on("request", (r) => {
		if (
			/^https?:/.test(r.url()) &&
			new URL(r.url()).origin !== new URL(url).origin
		)
			requests.push(r.url());
	});
	const btn = (name) => p.getByRole("button", { name, exact: true }).first();
	const click = (name) => btn(name).click();
	const see = (text) => p.getByText(text, { exact: true }).first().waitFor();
	const fit = async (name) => {
		await p.evaluate(() => document.fonts.ready);
		const w = await p.evaluate(() => document.documentElement.scrollWidth);
		assert(w <= width, `${name} width ${w} > ${width}`);
		if (process.env.SCREEN_DIR)
			await p.screenshot({
				path: `${process.env.SCREEN_DIR}/${name}${width}.png`,
				fullPage: true,
			});
	};
	await p.goto(url);
	await p.locator("#beranda").waitFor();
	await see("Coba Klaim Gratis");
	await fit("home");
	assert.equal(
		await p
			.locator(".winter i")
			.first()
			.evaluate((e) => getComputedStyle(e).animationName),
		"none",
	);
	await p.keyboard.press("Tab");
	assert.equal(
		await p.evaluate(() => document.activeElement.textContent),
		"Lewati ke konten",
	);
	await click("Tema terang");
	await fit("light");
	await click("Tema gelap");
	if (width <= 760) {
		await click("Menu");
		await p.keyboard.press("Escape");
		assert.equal(await btn("Menu").getAttribute("aria-expanded"), "false");
		await click("Menu");
	}
	await p.getByRole("link", { name: "FAQ", exact: true }).click();
	await p.locator("summary").first().click();
	assert(await p.locator("details[open]").count());
	await p.locator("footer .logo").click();
	await click("Coba Klaim Gratis");
	await p.keyboard.press("Escape");
	assert.equal(await p.locator("dialog[open]").count(), 0);
	await click("Masuk");
	if (width === 390) {
		await p.getByLabel("Coba simulasi gagal masuk").check();
		await click("Lanjutkan ke demo Google");
		await p.getByRole("alert").waitFor();
	}
	await click("Lanjutkan ke demo Google");
	await see("Belum dimulai");
	await fit("draft");
	assert(await btn("Tinjau klaim").isDisabled());
	await click("Salin");
	await p
		.locator("body")
		.getByText(/Tautan contoh disalin|Tautan dipilih/)
		.first()
		.waitFor();
	assert.equal(await p.locator("input:checked").count(), 0);
	for (const box of await p.locator("input[type=checkbox]").all())
		await box.check();
	const file = p.locator("input[type=file]").first();
	await file.setInputFiles({
		name: "bad.png",
		mimeType: "image/png",
		buffer: Buffer.from("fake"),
	});
	await p.getByRole("alert").waitFor();
	const jpeg = await p.locator(".eligible").screenshot({ type: "jpeg" });
	await file.setInputFiles({
		name: "example.jpg",
		mimeType: "image/jpeg",
		buffer: jpeg,
	});
	await see("example.jpg");
	const buffer = await p.locator(".eligible").screenshot();
	await file.setInputFiles({
		name: "proof.png",
		mimeType: "image/png",
		buffer,
	});
	await see("proof.png");
	await click("Hapus grup 1");
	await click("Pakai contoh grup 1");
	const transfer = await p.evaluateHandle((bytes) => {
		const d = new DataTransfer();
		d.items.add(
			new File([new Uint8Array(bytes)], "drop.png", { type: "image/png" }),
		);
		return d;
	}, Array.from(buffer));
	await p
		.locator(".slot")
		.nth(1)
		.dispatchEvent("drop", { dataTransfer: transfer });
	await click("Pakai contoh grup 3");
	await see("Siap diajukan");
	await see("drop.png");
	await fit("ready");
	await click("Tinjau klaim");
	await click("Kembali");
	const submit = async () => {
		await click("Tinjau klaim");
		await click("Kirim klaim");
		await see("Terkirim");
		await click("Lihat status klaim");
		await see("Menunggu tinjauan");
		await p.getByRole("link", { name: "Buka admin demo" }).click();
		await see("Tinjauan klaim");
	};
	await submit();
	await fit("admin");
	await p.getByLabel("Cari klaim").fill("missing");
	await see("Tidak ada hasil");
	await click("Hapus filter");
	await p.getByLabel("Filter status").selectOption("pending");
	assert.equal(await p.locator(".claim").count(), 3);
	const open = async () => {
		await p.getByLabel("Cari klaim").fill("Nara");
		await p.locator(".claim").click();
		await click("Perbesar bukti grup 1");
		assert(await p.locator(".large").evaluate((img) => img.naturalWidth > 0));
		await p.keyboard.press("Escape");
	};
	await open();
	assert(await btn("Tolak").isDisabled());
	await p.locator("textarea").fill("Perbaiki bukti pertama.");
	await click("Tolak");
	await click("Konfirmasi");
	await click("Dasbor mahasiswa");
	await see("Ditolak");
	await click("Perbaiki bukti");
	const chooser = p.waitForEvent("filechooser");
	await click("Ganti grup 1");
	await (await chooser).setFiles({
		name: "new.png",
		mimeType: "image/png",
		buffer,
	});
	await see("new.png");
	await submit();
	await open();
	await click("Setujui");
	await click("Konfirmasi");
	await click("Dasbor mahasiswa");
	await see("Disetujui");
	await click("Simulasikan pencatatan");
	await click("Simulasikan ketersediaan");
	await click("Aktifkan hadiah demo");
	await click("Simulasikan kuota habis");
	await see("Kuota habis");
	await click("Simulasi reset");
	await see("Aktif");
	await fit("approved");
	await click("Keluar");
	await click("Ya, atur ulang");
	await see("Masuk");
	await click("Mode demo");
	await click("Tinjau sebagai admin");
	await see("4 klaim ditampilkan");
	await p.close();
	console.log("PASS journey", width);
}
try {
	for (const width of [390, 1280]) await run(width);
	const p = await browser.newPage();
	await p.goto(url);
	await p.locator("#beranda").waitFor();
	for (const width of [320, 360, 375, 414, 768, 820, 1024, 1440]) {
		await p.setViewportSize({ width, height: 800 });
		for (const page of ["beranda", "admin", "dasbor"]) {
			await p.goto(`${url}#${page}`);
			await p.waitForTimeout(80);
			assert(
				await p.evaluate(
					() => document.documentElement.scrollWidth <= innerWidth,
				),
				`${page} overflows at ${width}`,
			);
		}
	}
	assert.deepEqual(errors, []);
	assert.deepEqual(requests, []);
	console.log(
		"PASS viewport checks, no external requests or uncaught errors during journeys",
	);
} finally {
	await browser.close();
}
