(() => {
  'use strict';

  const RELEASES_URL = 'https://github.com/qybaihe/skyphone/releases';
  const RELEASES_API = 'https://api.github.com/repos/qybaihe/skyphone/releases/latest';
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

  // Mobile navigation
  const navToggle = document.querySelector('.nav-toggle');
  const siteNav = document.getElementById('site-nav');

  function closeNav() {
    if (!navToggle || !siteNav) return;
    navToggle.setAttribute('aria-expanded', 'false');
    siteNav.classList.remove('is-open');
  }

  if (navToggle && siteNav) {
    navToggle.addEventListener('click', () => {
      const expanded = navToggle.getAttribute('aria-expanded') === 'true';
      navToggle.setAttribute('aria-expanded', String(!expanded));
      siteNav.classList.toggle('is-open', !expanded);
    });

    siteNav.addEventListener('click', (event) => {
      if (event.target.closest('a')) closeNav();
    });

    document.addEventListener('keydown', (event) => {
      if (event.key === 'Escape') closeNav();
    });

    document.addEventListener('click', (event) => {
      if (!siteNav.classList.contains('is-open')) return;
      if (!event.target.closest('.site-header')) closeNav();
    });
  }

  // Active section highlighting in navbar
  const navAnchors = Array.from(document.querySelectorAll('.nav-links > a[href^="#"]'));
  const observedSections = navAnchors
    .map((link) => document.querySelector(link.getAttribute('href')))
    .filter(Boolean);

  if ('IntersectionObserver' in window && observedSections.length > 0) {
    const spy = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          const id = `#${entry.target.id}`;
          navAnchors.forEach((link) => {
            link.classList.toggle('is-current', link.getAttribute('href') === id);
          });
        });
      },
      { rootMargin: '-25% 0px -60% 0px', threshold: 0 }
    );
    observedSections.forEach((section) => spy.observe(section));
  }

  // Toast feedback
  const toast = document.getElementById('toast');
  let toastTimer = null;

  function showToast(message) {
    if (!toast) return;
    toast.textContent = message;
    toast.classList.add('is-visible');
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      toast.classList.remove('is-visible');
    }, 2200);
  }

  async function writeClipboard(text) {
    if (navigator.clipboard && window.isSecureContext) {
      try {
        await navigator.clipboard.writeText(text);
        return true;
      } catch (_) {
        // Fall back to execCommand when clipboard permission is unavailable.
      }
    }
    const textarea = document.createElement('textarea');
    textarea.value = text;
    textarea.setAttribute('readonly', '');
    textarea.style.position = 'fixed';
    textarea.style.top = '0';
    textarea.style.left = '0';
    textarea.style.opacity = '0';
    document.body.appendChild(textarea);
    textarea.focus();
    textarea.select();
    textarea.setSelectionRange(0, text.length);
    let ok = false;
    try {
      ok = document.execCommand('copy');
    } catch (_) {
      ok = false;
    }
    document.body.removeChild(textarea);
    return ok;
  }

  // Copy buttons
  document.querySelectorAll('[data-copy]').forEach((button) => {
    button.addEventListener('click', async () => {
      const text = button.getAttribute('data-copy') || '';
      let copied = false;
      try {
        copied = await writeClipboard(text);
      } catch (_) {
        copied = false;
      }

      if (!copied) {
        showToast('Copy failed — select the command manually');
        return;
      }

      const label = button.querySelector('.copy-label');
      const originalLabel = label ? label.textContent : '';
      button.classList.add('is-copied');
      if (label) label.textContent = 'Copied';
      showToast('Copied to clipboard');

      window.setTimeout(() => {
        button.classList.remove('is-copied');
        if (label) label.textContent = originalLabel;
      }, 2000);
    });
  });

  // Quick start OS tabs
  const osTabs = Array.from(document.querySelectorAll('.os-tab'));
  const osPanels = Array.from(document.querySelectorAll('[data-os-panel]'));

  function activateOsTab(tab) {
    const target = tab.getAttribute('data-os');
    osTabs.forEach((item) => {
      const active = item === tab;
      item.classList.toggle('is-active', active);
      item.setAttribute('aria-selected', String(active));
      item.tabIndex = active ? 0 : -1;
    });
    osPanels.forEach((panel) => {
      panel.hidden = panel.getAttribute('data-os-panel') !== target;
    });
  }

  osTabs.forEach((tab, index) => {
    tab.addEventListener('click', () => activateOsTab(tab));
    tab.addEventListener('keydown', (event) => {
      let nextIndex = null;
      if (event.key === 'ArrowRight') nextIndex = (index + 1) % osTabs.length;
      if (event.key === 'ArrowLeft') nextIndex = (index - 1 + osTabs.length) % osTabs.length;
      if (event.key === 'Home') nextIndex = 0;
      if (event.key === 'End') nextIndex = osTabs.length - 1;
      if (nextIndex === null) return;
      event.preventDefault();
      osTabs[nextIndex].focus();
      activateOsTab(osTabs[nextIndex]);
    });
  });

  // Interactive live phone demo
  const scenarios = {
    wechat: {
      title: 'Opening WeChat',
      pkg: 'com.tencent.mm',
      chat: "Alice: I'm 5 min away",
      meta: 'Delivered · just now',
      voice: '“Open WeChat and tell Alice I\'m 5 minutes away”',
      text: '$ skyphone run --text "Message Alice on WeChat: 5 min away" --once',
      tapX: '42%',
      tapY: '56%',
    },
    battery: {
      title: 'Settings → Battery',
      pkg: 'com.android.settings',
      chat: 'Battery 84% · Screen 3h 12m',
      meta: 'Camera 18% · WeChat 11%',
      voice: '“Open Settings and check my battery usage”',
      text: '$ skyphone run --text "Open Settings and check battery usage" --once',
      tapX: '64%',
      tapY: '48%',
    },
    camera: {
      title: 'Opening Camera',
      pkg: 'com.android.camera2',
      chat: 'Switched to rear lens · 1×',
      meta: 'Gesture focus · ~2ms tap',
      voice: '“Open the camera and switch to the rear lens”',
      text: '$ skyphone open camera && skyphone run --once',
      tapX: '50%',
      tapY: '70%',
    },
  };

  const demoStage = document.querySelector('.demo-stage');
  const demoTitle = document.getElementById('demo-app-title');
  const demoPkg = document.getElementById('demo-app-pkg');
  const demoChat = document.getElementById('demo-chat-text');
  const demoMeta = document.getElementById('demo-chat-meta');
  const demoTap = document.getElementById('demo-tap');
  const demoTranscript = document.getElementById('demo-transcript');
  const scenarioChips = Array.from(document.querySelectorAll('[data-scenario]'));
  const modeButtons = Array.from(document.querySelectorAll('[data-demo-mode]'));

  let currentScenario = 'wechat';
  let currentMode = 'voice';

  function renderTranscript() {
    if (!demoTranscript) return;
    const scenario = scenarios[currentScenario];
    demoTranscript.textContent = currentMode === 'voice' ? scenario.voice : scenario.text;
  }

  scenarioChips.forEach((chip) => {
    chip.addEventListener('click', () => {
      const key = chip.getAttribute('data-scenario');
      const scenario = scenarios[key];
      if (!scenario) return;
      currentScenario = key;

      scenarioChips.forEach((item) => item.classList.toggle('is-active', item === chip));
      if (demoTitle) demoTitle.textContent = scenario.title;
      if (demoPkg) demoPkg.textContent = scenario.pkg;
      if (demoChat) demoChat.textContent = scenario.chat;
      if (demoMeta) demoMeta.textContent = scenario.meta;
      if (demoTap) {
        demoTap.style.left = scenario.tapX;
        demoTap.style.top = scenario.tapY;
        if (!reducedMotion.matches) {
          demoTap.animate(
            [
              { transform: 'translate(-50%, -50%) scale(0.75)', opacity: 0.4 },
              { transform: 'translate(-50%, -50%) scale(1.25)', opacity: 1 },
              { transform: 'translate(-50%, -50%) scale(1)', opacity: 1 },
            ],
            { duration: 420, easing: 'ease-out' }
          );
        }
      }
      renderTranscript();
    });
  });

  modeButtons.forEach((button) => {
    button.addEventListener('click', () => {
      currentMode = button.getAttribute('data-demo-mode') || 'voice';
      modeButtons.forEach((item) => {
        const active = item === button;
        item.classList.toggle('is-active', active);
        item.setAttribute('aria-pressed', String(active));
      });
      if (demoStage) demoStage.setAttribute('data-mode', currentMode);
      renderTranscript();
    });
  });

  // GitHub Releases API with graceful fallback
  function detectPreferredCli(assets) {
    const ua = (navigator.userAgent || '').toLowerCase();
    const cliAssets = assets.filter((asset) => {
      const name = asset.name.toLowerCase();
      const archive = name.endsWith('.tar.gz') || name.endsWith('.zip') || name.endsWith('.tgz');
      const desktopBundle = name.endsWith('.app.tar.gz') || name.includes('setup') || name.endsWith('.sig');
      return archive && !desktopBundle;
    });
    if (cliAssets.length === 0) return null;

    const isArm = ua.includes('arm64') || ua.includes('aarch64');
    const pick = (predicate) => cliAssets.find((asset) => predicate(asset.name.toLowerCase()));

    if (ua.includes('mac')) {
      return (
        pick((n) => n.includes('darwin') && (isArm ? n.includes('aarch64') || n.includes('arm64') : n.includes('x86_64') || n.includes('x64'))) ||
        pick((n) => n.includes('apple-darwin')) ||
        pick((n) => n.includes('macos') || n.includes('darwin'))
      );
    }
    if (ua.includes('win')) {
      return pick((n) => (n.includes('windows') || n.includes('pc-windows')) && n.endsWith('.zip')) || pick((n) => n.includes('windows'));
    }
    return pick((n) => n.includes('linux') && n.includes('gnu')) || pick((n) => n.includes('linux'));
  }

  function matchPlatformAsset(assets, platform) {
    const lower = assets.map((asset) => ({ asset, name: asset.name.toLowerCase() }));
    if (platform === 'macos-arm64') {
      const hit = lower.find(
        ({ name }) =>
          name.endsWith('.dmg') &&
          (name.includes('aarch64') || name.includes('arm64') || name.includes('apple-silicon')) &&
          !name.includes('x64') &&
          !name.includes('x86_64') &&
          !name.includes('intel')
      );
      return hit ? hit.asset : null;
    }
    if (platform === 'macos-x64') {
      const hit = lower.find(
        ({ name }) =>
          name.endsWith('.dmg') && (name.includes('x86_64') || name.includes('x64') || name.includes('intel'))
      );
      return hit ? hit.asset : null;
    }
    if (platform === 'windows-x64') {
      const hit =
        lower.find(({ name }) => name.endsWith('.msi') && (name.includes('x64') || name.includes('x86_64'))) ||
        lower.find(({ name }) => name.endsWith('.msi'));
      return hit ? hit.asset : null;
    }
    if (platform === 'cli') {
      return detectPreferredCli(assets);
    }
    return null;
  }

  async function loadLatestRelease() {
    const badge = document.getElementById('release-badge');
    if (!badge || typeof window.fetch !== 'function') return;

    const controller = new AbortController();
    const timeout = window.setTimeout(() => controller.abort(), 4500);

    try {
      const response = await window.fetch(RELEASES_API, {
        headers: { Accept: 'application/vnd.github+json' },
        signal: controller.signal,
      });
      if (!response.ok) return;

      const release = await response.json();
      if (!release || !release.tag_name) return;

      badge.textContent = `Latest release · ${release.tag_name}`;
      badge.setAttribute('data-state', 'live');

      const releasePage = release.html_url || RELEASES_URL;
      const fallbackLink = document.getElementById('releases-fallback-link');
      if (fallbackLink) fallbackLink.href = releasePage;

      const assets = Array.isArray(release.assets) ? release.assets : [];
      document.querySelectorAll('.download-card[data-platform]').forEach((card) => {
        const match = matchPlatformAsset(assets, card.getAttribute('data-platform'));
        card.href = match ? match.browser_download_url : releasePage;
        if (match) {
          card.setAttribute('title', `Download ${match.name}`);
        }
      });
    } catch (_) {
      // Offline, rate-limited, or no published release yet: keep GitHub Releases links.
    } finally {
      window.clearTimeout(timeout);
    }
  }

  loadLatestRelease();
})();
