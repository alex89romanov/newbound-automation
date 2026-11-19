"""Minimal headless Chrome over the DevTools protocol (own temp profile)."""
import base64, json, os, subprocess, tempfile, time, urllib.request, itertools, shutil, socket
from websockets.sync.client import connect


def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p


class Chrome:
    def __init__(self):
        self.prof = tempfile.mkdtemp(prefix="qa6-chrome-")
        self.port = free_port()
        self.proc = subprocess.Popen(["google-chrome", "--headless=new", f"--remote-debugging-port={self.port}",
            f"--user-data-dir={self.prof}", "--no-first-run", "--no-default-browser-check", "--disable-gpu",
            "--hide-scrollbars", "--force-device-scale-factor=1", "--font-render-hinting=none", "about:blank"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(100):
            try:
                tabs = json.loads(urllib.request.urlopen(f"http://127.0.0.1:{self.port}/json").read())
                pages = [t for t in tabs if t["type"] == "page"]
                if pages:
                    break
            except Exception:
                pass
            time.sleep(0.1)
        self.ws = connect(pages[0]["webSocketDebuggerUrl"], max_size=None)
        self.ids = itertools.count(1)
        self.send("Page.enable"); self.send("Runtime.enable"); self.send("Network.enable")
        self.errors = []

    def send(self, method, **params):
        i = next(self.ids)
        self.ws.send(json.dumps({"id": i, "method": method, "params": params}))
        while True:
            m = json.loads(self.ws.recv())
            if m.get("id") == i:
                if "error" in m:
                    raise RuntimeError(f"{method}: {m['error']}")
                return m.get("result", {})
            if m.get("method") == "Runtime.exceptionThrown":
                self.errors.append(m["params"]["exceptionDetails"].get("exception", {}).get("description", "?")[:300])
            if m.get("method") == "Runtime.consoleAPICalled" and m["params"]["type"] == "error":
                self.errors.append("console: " + " ".join(str(a.get("value", a.get("description", ""))) for a in m["params"]["args"])[:300])

    def viewport(self, w, h):
        self.send("Emulation.setDeviceMetricsOverride", width=w, height=h, deviceScaleFactor=1, mobile=False)

    def cookie(self, url, name, value):
        self.send("Network.setCookie", url=url, name=name, value=value, path="/")

    def js(self, expr, await_promise=True):
        r = self.send("Runtime.evaluate", expression=expr, awaitPromise=await_promise, returnByValue=True)
        if "exceptionDetails" in r:
            raise RuntimeError(r["exceptionDetails"].get("exception", {}).get("description", str(r["exceptionDetails"]))[:800])
        return r.get("result", {}).get("value")

    def goto(self, url):
        self.send("Page.navigate", url=url)
        t0 = time.time()
        while time.time() - t0 < 20:
            try:
                if self.js("document.readyState") == "complete":
                    break
            except Exception:
                pass
            time.sleep(0.1)

    def wait(self, cond, t=10):
        t0 = time.time()
        while time.time() - t0 < t:
            try:
                if self.js(cond):
                    return True
            except Exception:
                pass
            time.sleep(0.1)
        return False

    def shot(self, path, full=False, quality=80):
        params = {"format": "jpeg", "quality": quality}
        if full:
            params["captureBeyondViewport"] = False
        r = self.send("Page.captureScreenshot", **params)
        with open(path, "wb") as f:
            f.write(base64.b64decode(r["data"]))

    def close(self):
        try:
            self.ws.close()
        except Exception:
            pass
        self.proc.terminate()
        try:
            self.proc.wait(5)
        except Exception:
            self.proc.kill()
        shutil.rmtree(self.prof, ignore_errors=True)
