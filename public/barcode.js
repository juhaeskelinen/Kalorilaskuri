// Reaaliaikainen viivakoodin luku kameran videokuvasta (html5-qrcode, toimii Android & iOS Safarissa).
let activeScanner = null;
let activeResolve = null;

async function ensureHtml5Qrcode() {
  if (window.Html5Qrcode) return true;
  await new Promise((resolve, reject) => {
    const s = document.createElement("script");
    s.src = "https://unpkg.com/html5-qrcode@2.3.8/html5-qrcode.min.js";
    s.onload = resolve;
    s.onerror = reject;
    document.head.appendChild(s);
  }).catch(() => {});
  return Boolean(window.Html5Qrcode);
}

window.kalorilaskuriStopLiveScan = async function () {
  const scanner = activeScanner;
  activeScanner = null;
  if (scanner) {
    try {
      if (scanner.isScanning) {
        await scanner.stop();
      }
      scanner.clear();
    } catch (_) {
      // Ignoroidaan sulkemisen aikaiset virheet
    }
  }
  if (activeResolve) {
    const resolve = activeResolve;
    activeResolve = null;
    resolve("");
  }
};

window.kalorilaskuriStartLiveScan = async function (containerId) {
  await window.kalorilaskuriStopLiveScan();

  const ok = await ensureHtml5Qrcode();
  if (!ok) {
    return "ERROR:Viivakoodikirjaston lataus epäonnistui";
  }

  // Odota että container on DOM:ssa
  let container = document.getElementById(containerId);
  for (let i = 0; i < 10 && !container; i++) {
    await new Promise((r) => setTimeout(r, 30));
    container = document.getElementById(containerId);
  }
  if (!container) {
    return "ERROR:Kameranäkymä ei auennut";
  }

  const formats = window.Html5QrcodeSupportedFormats
    ? [
        window.Html5QrcodeSupportedFormats.EAN_13,
        window.Html5QrcodeSupportedFormats.EAN_8,
        window.Html5QrcodeSupportedFormats.UPC_A,
        window.Html5QrcodeSupportedFormats.UPC_E,
        window.Html5QrcodeSupportedFormats.CODE_128,
      ]
    : undefined;

  const scanner = formats
    ? new window.Html5Qrcode(containerId, { formatsToSupport: formats })
    : new window.Html5Qrcode(containerId);
  activeScanner = scanner;

  return await new Promise(async (resolve) => {
    activeResolve = resolve;
    try {
      await scanner.start(
        { facingMode: "environment" },
        {
          fps: 10,
          qrbox: { width: 260, height: 140 },
          aspectRatio: 1.33,
        },
        async (decodedText) => {
          if (activeResolve === resolve) {
            activeResolve = null;
            activeScanner = null;
            try {
              await scanner.stop();
              scanner.clear();
            } catch (_) {}
            resolve(decodedText || "");
          }
        },
        () => {
          // Kehyksessä ei vielä viivakoodia
        }
      );
    } catch (err) {
      if (activeResolve === resolve) {
        activeResolve = null;
        activeScanner = null;
        resolve("ERROR:Kameraa ei saatu avattua (tarkista lupa ja HTTPS)");
      }
    }
  });
};
