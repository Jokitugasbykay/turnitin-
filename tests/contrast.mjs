import { chromium } from "playwright";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
const require = createRequire(import.meta.url);
const b = await chromium.launch({
	executablePath: process.env.CHROMIUM_PATH || undefined,
});
try {
	for (const theme of ["dark", "light"]) {
		const p = await b.newPage({ reducedMotion: "reduce" });
		await p.goto(new URL("../index.html", import.meta.url).href);
		await p.locator(".hero").waitFor();
		if (theme === "light") await p.locator(".theme").click();
		await p.addScriptTag({ path: require.resolve("axe-core/axe.min.js") });
		const scan = async (name) => {
			await p.evaluate(() => document.fonts.ready);
			const issues = await p.evaluate(async () =>
				(await window.axe.run()).violations.map((v) => [
					v.id,
					v.nodes.map((n) => [n.target, n.failureSummary]),
				]),
			);
			console.log(theme, name, JSON.stringify(issues).slice(0, 1600));
			assert.equal(issues.length, 0);
		};
		await scan("home");
		await p.locator(".enter").click();
		await scan("login");
		await p.locator("[data-enter]").click();
		await p.locator(".board").waitFor();
		await scan("student");
		await p.locator("footer a[href='#admin']").click();
		await p.locator(".claim").first().waitFor();
		await scan("admin");
		await p.locator(".claim").first().click();
		await scan("review");
		await p.close();
	}
} finally {
	await b.close();
}
