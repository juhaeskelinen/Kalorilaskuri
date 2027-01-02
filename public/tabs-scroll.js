(() => {
  const initializedKey = "__kalorilaskuriTabScrollInitialized";
  if (window[initializedKey]) return;
  window[initializedKey] = true;

  let previousY = Math.max(0, window.scrollY);
  let directionDistance = 0;
  let lastDirection = 0;
  let framePending = false;
  const directionThreshold = 4;

  function setTabsHidden(hidden) {
    if (document.body) {
      document.body.classList.toggle("tabs-hidden", hidden);
    }
  }

  function updateScrollDirection() {
    framePending = false;
    const currentY = Math.max(0, window.scrollY || document.documentElement.scrollTop || 0);
    const delta = currentY - previousY;
    previousY = currentY;

    if (currentY <= 8) {
      directionDistance = 0;
      lastDirection = 0;
      setTabsHidden(false);
      return;
    }
    if (delta === 0) return;

    const direction = Math.sign(delta);
    if (direction !== lastDirection) {
      directionDistance = 0;
      lastDirection = direction;
    }
    directionDistance += Math.abs(delta);

    if (directionDistance >= directionThreshold) {
      setTabsHidden(direction > 0);
      directionDistance = 0;
    }
  }

  window.addEventListener(
    "scroll",
    () => {
      if (framePending) return;
      framePending = true;
      window.requestAnimationFrame(updateScrollDirection);
    },
    { passive: true }
  );

  document.addEventListener("focusin", (event) => {
    if (event.target instanceof Element && event.target.closest(".ui-tabs-list")) {
      setTabsHidden(false);
    }
  });
})();
