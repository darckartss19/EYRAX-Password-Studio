"""Recovery form regression in real Edge; IPC mocked, synthetic phrases only."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

ui = Path(__file__).resolve().parents[1] / "ui" / "index.html"
mock = """
window.testCalls=[];
window.__TAURI__={core:{invoke:async(command,{request})=>{
  window.testCalls.push(request.action);
  if(request.action==='create') return {kind:'summary',value:{revision:0,dirty:false,entries:[],trash:[]}};
  return {kind:'cancelled'};
}}};
"""
with sync_playwright() as playwright:
    browser = playwright.chromium.launch(channel="msedge", headless=True)
    try:
        page = browser.new_page()
        page.set_default_timeout(5000)
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.add_init_script(mock)
        for mode in ("backup", "restore-backup"):
            page.goto(ui.as_uri())
            if mode == "backup":
                page.locator("#master").fill("frase-ficticia-de-prueba")
                page.get_by_role("button", name="Crear nueva", exact=True).click()
                expect(page.locator("#backup")).to_be_visible()
            page.locator(f"#{mode}").click()
            form = page.locator("#recovery-form")
            form.locator('[name="recovery"]').fill("recuperacion-ficticia")
            if mode == "backup":
                form.locator('[name="repeat"]').fill("otra-frase-ficticia")
            else:
                form.locator('[name="master"]').fill("maestra-ficticia-primera")
                form.locator('[name="masterRepeat"]').fill("maestra-ficticia-distinta")
            before = page.evaluate("testCalls.filter(x => ['backup','restore_backup'].includes(x)).length")
            page.locator("#recovery-submit").click()
            expect(page.locator("#recovery-dialog").get_by_role("alert")).to_have_text("Las frases repetidas deben coincidir.")
            assert page.evaluate("testCalls.filter(x => ['backup','restore_backup'].includes(x)).length") == before, "Mismatch must not reach native IPC"
            assert not errors, errors
            page.locator('#recovery-dialog [data-close]').click()
            page.locator(f"#{mode}").click()
            expect(page.locator("#recovery-dialog").get_by_role("alert")).to_be_empty()
            expect(form.locator('[name="recovery"]')).to_have_value("")
            assert form.locator('[name="recovery"]').get_attribute("type") == "password"
            page.locator('#recovery-dialog [data-close]').click()
            page.locator(f"#{mode}").click()
            form.locator('[name="recovery"]').fill("recuperacion-ficticia")
            if mode == "backup":
                form.locator('[name="repeat"]').fill("recuperacion-ficticia")
            else:
                for name in ("master", "masterRepeat"):
                    form.locator(f'[name="{name}"]').fill("maestra-ficticia-igual")
            page.locator("#show-recovery").check()
            assert form.locator('[name="recovery"]').get_attribute("type") == "text"
            page.locator("#recovery-submit").click()
            expect(page.locator("#recovery-dialog")).not_to_be_visible()
            action = "backup" if mode == "backup" else "restore_backup"
            assert page.evaluate("testCalls.filter(x => ['backup','restore_backup'].includes(x)).at(-1)") == action
            page.locator(f"#{mode}").click()
            expect(form.locator('[name="recovery"]')).to_have_value("")
            assert form.locator('[name="recovery"]').get_attribute("type") == "password"
            page.locator('#recovery-dialog [data-close]').click()
        assert not errors, errors
        print("PASS: backup/restore mismatch blocks IPC; valid requests, mocked cancellation and masked empty reopen")
    finally:
        browser.close()
