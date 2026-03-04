from playwright.sync_api import sync_playwright

def run_verification():
    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        page = browser.new_page()

        # Navegar a la página principal
        page.goto("http://localhost:5173")

        # Tomar una captura de pantalla para depuración
        page.screenshot(path="jules-scratch/verification/debug_screenshot.png")

        browser.close()

if __name__ == "__main__":
    run_verification()