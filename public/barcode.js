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

async function loadImageToCanvas(file, maxSide = 1280) {
  const bitmap = await createImageBitmap(file);
  const scale = Math.min(1, maxSide / Math.max(bitmap.width, bitmap.height));
  const w = Math.max(1, Math.round(bitmap.width * scale));
  const h = Math.max(1, Math.round(bitmap.height * scale));
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d");
  ctx.drawImage(bitmap, 0, 0, w, h);
  if (bitmap.close) bitmap.close();
  return canvas;
}

function rotateCanvas90(src) {
  const dst = document.createElement("canvas");
  dst.width = src.height;
  dst.height = src.width;
  const ctx = dst.getContext("2d");
  ctx.translate(dst.width / 2, dst.height / 2);
  ctx.rotate(Math.PI / 2);
  ctx.drawImage(src, -src.width / 2, -src.height / 2);
  return dst;
}

function canvasToFile(canvas, name) {
  return new Promise((resolve, reject) => {
    canvas.toBlob(
      (blob) => {
        if (!blob) return reject(new Error("Kuvan muunnos epäonnistui"));
        resolve(new File([blob], name, { type: "image/jpeg" }));
      },
      "image/jpeg",
      0.92
    );
  });
}

async function tryDecodeCanvas(canvas, formats) {
  if ("BarcodeDetector" in window) {
    try {
      const detector = new window.BarcodeDetector({
        formats: ["ean_13", "ean_8", "upc_a", "upc_e", "code_128"],
      });
      const barcodes = await detector.detect(canvas);
      if (barcodes && barcodes.length > 0 && barcodes[0].rawValue) {
        return barcodes[0].rawValue;
      }
    } catch (_) {
      // Jatketaan html5-qrcodeen
    }
  }

  if (window.Html5Qrcode) {
    const tmpId = "qr-tmp-reader";
    let tmp = document.getElementById(tmpId);
    if (!tmp) {
      tmp = document.createElement("div");
      tmp.id = tmpId;
      tmp.style.display = "none";
      document.body.appendChild(tmp);
    }
    const resizedFile = await canvasToFile(canvas, "barcode.jpg");
    const scanner = formats
      ? new window.Html5Qrcode(tmpId, { formatsToSupport: formats })
      : new window.Html5Qrcode(tmpId);
    try {
      const result = await scanner.scanFile(resizedFile, false);
      try {
        scanner.clear();
      } catch (_) {}
      if (result) return result;
    } catch (_) {
      try {
        scanner.clear();
      } catch (_) {}
    }
  }

  return "";
}

window.kalorilaskuriScanBarcode = async function (inputId) {
  const input = document.getElementById(inputId);
  if (!input || !input.files || input.files.length === 0) {
    return "";
  }
  const file = input.files[0];
  try {
    await ensureHtml5Qrcode();
    const formats = window.Html5QrcodeSupportedFormats
      ? [
          window.Html5QrcodeSupportedFormats.EAN_13,
          window.Html5QrcodeSupportedFormats.EAN_8,
          window.Html5QrcodeSupportedFormats.UPC_A,
          window.Html5QrcodeSupportedFormats.UPC_E,
          window.Html5QrcodeSupportedFormats.CODE_128,
        ]
      : undefined;

    const canvas = await loadImageToCanvas(file, 1280);
    let code = await tryDecodeCanvas(canvas, formats);
    if (!code) {
      const rotated = rotateCanvas90(canvas);
      code = await tryDecodeCanvas(rotated, formats);
    }
    // Tyhjennä input, jotta saman kuvan voi valita uudelleen.
    input.value = "";
    return code || "ERROR:Viivakoodia ei löytynyt kuvasta (kokeile lähempää tai Skannaa-nappia)";
  } catch (err) {
    input.value = "";
    return "ERROR:Kuvan luku epäonnistui (" + (err && err.message ? err.message : "tuntematon virhe") + ")";
  }
};
