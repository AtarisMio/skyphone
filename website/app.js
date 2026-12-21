(() => {
  'use strict';

  const RELEASES_URL = 'https://github.com/qybaihe/skyphone/releases';
  const RELEASES_API = 'https://api.github.com/repos/qybaihe/skyphone/releases/latest';
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
  const t = (key, vars) => (window.skyphoneI18n ? window.skyphoneI18n.t(key, vars) : key);

  // Sticky header elevation on scroll
  const siteHeader = document.querySelector('.site-header');
  function syncHeaderScroll() {
    if (!siteHeader) return;
    siteHeader.classList.toggle('is-scrolled', window.scrollY > 8);
  }
  syncHeaderScroll();
  window.addEventListener('scroll', syncHeaderScroll, { passive: true });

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

  // Reserve copy-label width across Copy/Copied to prevent layout shift in all locales
  const copyButtons = Array.from(document.querySelectorAll('[data-copy]'));
  function syncCopyLabelWidths() {
    const copyText = t('ui.copy');
    const copiedText = t('ui.copied');
    copyButtons.forEach((button) => {
      const label = button.querySelector('.copy-label');
      if (!label) return;
      const prev = label.textContent;
      label.style.minWidth = '0px';
      label.textContent = copyText;
      const w1 = label.getBoundingClientRect().width;
      label.textContent = copiedText;
      const w2 = label.getBoundingClientRect().width;
      label.textContent = prev;
      label.style.setProperty('--copy-label-min', `${Math.ceil(Math.max(w1, w2))}px`);
    });
  }
  syncCopyLabelWidths();

  // Bento card cursor spotlight (21st.dev / fancy-ui pattern)
  if (window.matchMedia('(hover: hover)').matches && !reducedMotion.matches) {
    document.querySelectorAll('.feature-card').forEach((card) => {
      card.addEventListener('pointermove', (event) => {
        const rect = card.getBoundingClientRect();
        card.style.setProperty('--mx', `${event.clientX - rect.left}px`);
        card.style.setProperty('--my', `${event.clientY - rect.top}px`);
      });
    });
  }

  // Copy buttons
  copyButtons.forEach((button) => {
    button.addEventListener('click', async () => {
      const text = button.getAttribute('data-copy') || '';
      let copied = false;
      try {
        copied = await writeClipboard(text);
      } catch (_) {
        copied = false;
      }

      if (!copied) {
        showToast(t('ui.toastFailed'));
        return;
      }

      const label = button.querySelector('.copy-label');
      const cmdPanel = button.closest('.hero-cmd');
      button.classList.add('is-copied');
      if (cmdPanel) cmdPanel.classList.add('is-copied');
      if (label) label.textContent = t('ui.copied');
      showToast(t('ui.toastCopied'));

      window.setTimeout(() => {
        button.classList.remove('is-copied');
        if (cmdPanel) cmdPanel.classList.remove('is-copied');
        if (label) label.textContent = t('ui.copy');
      }, 2000);
    });
  });

  // Download cards: tactile progress sweep -> check badge (inspired by beUI Download Button, MIT)
  document.querySelectorAll('.download-card').forEach((card) => {
    let resetTimer = null;
    card.addEventListener('click', () => {
      if (reducedMotion.matches) return;
      window.clearTimeout(resetTimer);
      card.classList.remove('is-downloading', 'is-done');
      void card.offsetWidth;
      card.classList.add('is-downloading');
      resetTimer = window.setTimeout(() => {
        card.classList.remove('is-downloading');
        card.classList.add('is-done');
        resetTimer = window.setTimeout(() => {
          card.classList.remove('is-done');
        }, 1400);
      }, 820);
    });
  });

  // Giant footer wordmark: pointer proximity lift (inspired by 21st.dev Giant Wordmark Footer)
  const wordmark = document.querySelector('.footer-wordmark');
  if (wordmark && !reducedMotion.matches && window.matchMedia('(hover: hover)').matches) {
    const letters = Array.from(wordmark.querySelectorAll('span'));
    wordmark.addEventListener('pointermove', (event) => {
      letters.forEach((letter) => {
        const rect = letter.getBoundingClientRect();
        const center = rect.left + rect.width / 2;
        const near = Math.abs(event.clientX - center) < rect.width * 0.95;
        letter.classList.toggle('is-near', near);
      });
    });
    wordmark.addEventListener('pointerleave', () => {
      letters.forEach((letter) => letter.classList.remove('is-near'));
    });
  }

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

  function bindTabKeys(tabs, activate) {
    tabs.forEach((tab, index) => {
      tab.addEventListener('click', () => activate(tab));
      tab.addEventListener('keydown', (event) => {
        let nextIndex = null;
        if (event.key === 'ArrowRight') nextIndex = (index + 1) % tabs.length;
        if (event.key === 'ArrowLeft') nextIndex = (index - 1 + tabs.length) % tabs.length;
        if (event.key === 'Home') nextIndex = 0;
        if (event.key === 'End') nextIndex = tabs.length - 1;
        if (nextIndex === null) return;
        event.preventDefault();
        tabs[nextIndex].focus();
        activate(tabs[nextIndex]);
      });
    });
  }

  bindTabKeys(osTabs, activateOsTab);

  // Desktop app interactive 3-state showcase
  const appTabs = Array.from(document.querySelectorAll('[data-app-tab]'));
  const appPanels = Array.from(document.querySelectorAll('[data-app-panel]'));
  const appDots = Array.from(document.querySelectorAll('[data-app-dot]'));
  const appCaptionTitle = document.getElementById('app-caption-title');
  const appCaptionDesc = document.getElementById('app-caption-desc');
  const appWindowTitle = document.getElementById('app-window-title');

  const APP_STATE_KEYS = {
    connected: ['app.winConnected', 'app.capConnectedTitle', 'app.capConnectedDesc'],
    signin: ['app.winSignin', 'app.capSigninTitle', 'app.capSigninDesc'],
    idle: ['app.winIdle', 'app.capIdleTitle', 'app.capIdleDesc'],
  };
  let currentAppState = 'connected';

  function renderAppStateCaption() {
    const keys = APP_STATE_KEYS[currentAppState];
    if (!keys) return;
    if (appCaptionTitle) appCaptionTitle.textContent = t(keys[1]);
    if (appCaptionDesc) appCaptionDesc.textContent = t(keys[2]);
    if (appWindowTitle) appWindowTitle.textContent = t(keys[0]);
  }

  function activateAppTab(tab) {
    const key = tab.getAttribute('data-app-tab');
    if (!APP_STATE_KEYS[key]) return;
    currentAppState = key;
    appTabs.forEach((item) => {
      const active = item === tab;
      item.classList.toggle('is-active', active);
      item.setAttribute('aria-selected', String(active));
      item.tabIndex = active ? 0 : -1;
    });
    appPanels.forEach((panel) => {
      panel.hidden = panel.getAttribute('data-app-panel') !== key;
    });
    appDots.forEach((dot) => {
      dot.classList.toggle('is-active', dot.getAttribute('data-app-dot') === key);
    });
    renderAppStateCaption();
  }

  if (appTabs.length > 0) bindTabKeys(appTabs, activateAppTab);

  // Lightweight shell syntax highlighting (text-node only, preserves existing spans)
  const SHELL_TOKEN = /("[^"\n]*")|(https?:\/\/[^\s]+)|(&&)|(--[a-zA-Z0-9-]+)|(\b(?:skyphone|brew|git|cargo|sudo|apt-get)(?=\s|$))|(\b\d+(?:\.\d+)*(?::\d+)?\b)/g;
  const TOKEN_CLASSES = ['tok-str', 'tok-url', 'tok-op', 'tok-flag', 'tok-cmd', 'tok-num'];

  function highlightShellBlock(root) {
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
      acceptNode(node) {
        if (!node.nodeValue || !node.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
        const parent = node.parentElement;
        if (!parent || parent.closest('.c-muted, .c-prompt, .c-accent, .tok-cmd, .tok-flag, .tok-str, .tok-url, .tok-num, .tok-op')) {
          return NodeFilter.FILTER_REJECT;
        }
        return NodeFilter.FILTER_ACCEPT;
      },
    });

    const textNodes = [];
    let current = walker.nextNode();
    while (current) {
      textNodes.push(current);
      current = walker.nextNode();
    }

    textNodes.forEach((node) => {
      const text = node.nodeValue;
      SHELL_TOKEN.lastIndex = 0;
      let lastIndex = 0;
      let match = null;
      const frag = document.createDocumentFragment();
      let matchedAny = false;

      while ((match = SHELL_TOKEN.exec(text)) !== null) {
        matchedAny = true;
        if (match.index > lastIndex) {
          frag.appendChild(document.createTextNode(text.slice(lastIndex, match.index)));
        }
        const groupIndex = match.slice(1).findIndex((g) => g !== undefined);
        const span = document.createElement('span');
        span.className = TOKEN_CLASSES[groupIndex] || '';
        span.textContent = match[0];
        frag.appendChild(span);
        lastIndex = match.index + match[0].length;
      }

      if (!matchedAny) return;
      if (lastIndex < text.length) {
        frag.appendChild(document.createTextNode(text.slice(lastIndex)));
      }
      node.parentNode.replaceChild(frag, node);
    });
  }

  document.querySelectorAll('.code-window pre code, .agent-code, .tool-line code').forEach(highlightShellBlock);

  // Interactive live phone demo
  const SCENARIO_DEFS = {
    wechat: { prefix: 'demo.wechat', pkg: 'com.tencent.mm', tapX: '83%', tapY: '64%' },
    battery: { prefix: 'demo.battery', pkg: 'com.android.settings', tapX: '50%', tapY: '78%' },
    camera: { prefix: 'demo.camera', pkg: 'com.android.camera2', tapX: '50%', tapY: '78%' },
  };

  function getScenario(key) {
    const def = SCENARIO_DEFS[key];
    if (!def) return null;
    const p = def.prefix;
    return {
      appName: t(`${p}App`),
      title: t(`${p}Title`),
      pkg: def.pkg,
      chat: t(`${p}Chat`),
      meta: t(`${p}Meta`),
      voice: t(`${p}Voice`),
      text: t(`${p}Text`),
      tapX: def.tapX,
      tapY: def.tapY,
    };
  }

  const demoStage = document.querySelector('.demo-stage');
  const demoAppbar = document.getElementById('demo-appbar-name');
  const demoTitle = document.getElementById('demo-app-title');
  const demoPkg = document.getElementById('demo-app-pkg');
  const demoChat = document.getElementById('demo-chat-text');
  const demoMeta = document.getElementById('demo-chat-meta');
  const demoTap = document.getElementById('demo-tap');
  const demoTranscript = document.getElementById('demo-transcript');
  const demoSourceMode = document.getElementById('demo-source-mode');
  const modeGlider = document.querySelector('.mode-glider');
  const modeGroup = document.querySelector('.demo-mode');
  const scenarioChips = Array.from(document.querySelectorAll('[data-scenario]'));
  const modeButtons = Array.from(document.querySelectorAll('[data-demo-mode]'));

  let currentScenario = 'wechat';
  let currentMode = 'voice';
  let switchTimer = null;

  function syncModeGlider() {
    if (!modeGlider || !modeGroup) return;
    const active = modeButtons.find((btn) => btn.classList.contains('is-active')) || modeButtons[0];
    if (!active) return;
    const groupRect = modeGroup.getBoundingClientRect();
    const btnRect = active.getBoundingClientRect();
    if (!btnRect.width) return;
    modeGlider.style.width = `${btnRect.width}px`;
    modeGlider.style.transform = `translateX(${btnRect.left - groupRect.left - 3}px)`;
  }

  function renderTranscript() {
    if (!demoTranscript) return;
    const scenario = getScenario(currentScenario);
    if (!scenario) return;
    if (currentMode === 'voice') {
      demoTranscript.textContent = scenario.voice;
    } else {
      const parts = scenario.text.split(/(--[a-zA-Z0-9-]+)/g);
      const frag = document.createDocumentFragment();
      parts.forEach((part) => {
        if (/^--[a-zA-Z0-9-]+$/.test(part)) {
          const span = document.createElement('span');
          span.className = 'u-nowrap';
          span.textContent = part;
          frag.appendChild(span);
        } else if (part) {
          frag.appendChild(document.createTextNode(part));
        }
      });
      demoTranscript.replaceChildren(frag);
    }
    if (demoSourceMode) {
      demoSourceMode.textContent = currentMode === 'voice' ? '48 kHz Opus' : 'UTF-8 stdin';
    }
    syncModeGlider();
  }

  function applyScenario(scenario, animate = true) {
    if (!scenario) return;
    if (demoAppbar) demoAppbar.textContent = scenario.appName;
    if (demoTitle) demoTitle.textContent = scenario.title;
    if (demoPkg) demoPkg.textContent = scenario.pkg;
    if (demoChat) demoChat.textContent = scenario.chat;
    if (demoMeta) demoMeta.textContent = scenario.meta;
    if (demoTap) {
      demoTap.style.left = scenario.tapX;
      demoTap.style.top = scenario.tapY;
      if (animate && !reducedMotion.matches) {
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
  }

  scenarioChips.forEach((chip) => {
    chip.addEventListener('click', () => {
      const key = chip.getAttribute('data-scenario');
      if (!SCENARIO_DEFS[key]) return;
      currentScenario = key;
      scenarioChips.forEach((item) => item.classList.toggle('is-active', item === chip));

      window.clearTimeout(switchTimer);
      if (demoStage && !reducedMotion.matches) {
        demoStage.classList.add('is-switching');
        switchTimer = window.setTimeout(() => {
          applyScenario(getScenario(key));
          demoStage.classList.remove('is-switching');
        }, 150);
      } else {
        applyScenario(getScenario(key));
      }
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

  renderTranscript();
  window.addEventListener('resize', syncModeGlider, { passive: true });
  if (document.fonts && document.fonts.ready) {
    document.fonts.ready.then(() => {
      syncModeGlider();
      syncCopyLabelWidths();
    });
  }

  // Hero metric count-up micro-animation
  function animateMetrics() {
    if (reducedMotion.matches) return;
    document.querySelectorAll('.metrics-strip .metric dd').forEach((dd) => {
      const unitSpan = dd.querySelector('.metric-unit');
      if (unitSpan) return;
      const original = dd.textContent.trim();
      const match = original.match(/^(~?)(\d+(?:\.\d+)?)([a-z%]+)$/i);
      if (!match) return;
      const [, prefix, numStr, suffix] = match;
      const target = parseFloat(numStr);
      const decimals = numStr.includes('.') ? numStr.split('.')[1].length : 0;
      const duration = 850;
      const start = performance.now();

      function tick(now) {
        if (reducedMotion.matches) {
          dd.textContent = original;
          return;
        }
        const t = Math.min(1, (now - start) / duration);
        const eased = 1 - Math.pow(1 - t, 3);
        dd.textContent = `${prefix}${(target * eased).toFixed(decimals)}${suffix}`;
        if (t < 1) window.requestAnimationFrame(tick);
        else dd.textContent = original;
      }

      window.requestAnimationFrame(tick);
    });
  }

  animateMetrics();

  // Restrained IntersectionObserver scroll reveal (skips hero so first paint is instant)
  const revealTargets = Array.from(
    document.querySelectorAll(
      'main > section:not(.hero) .section-head, main > section:not(.hero) .feature-card, main > section:not(.hero) .pipeline-showcase, main > section:not(.hero) .step-card, main > section:not(.hero) .wireless-bar, main > section:not(.hero) .app-tour, main > section:not(.hero) .app-showcase-cta, main > section:not(.hero) .agent-setup, main > section:not(.hero) .codex-window, main > section:not(.hero) .speed-card, main > section:not(.hero) .table-wrap, main > section:not(.hero) .reasoning-note, main > section:not(.hero) .compat-card, main > section:not(.hero) .limit-callout, main > section:not(.hero) .download-card, main > section:not(.hero) .source-install, main > section:not(.hero) .faq-item'
    )
  );

  if ('IntersectionObserver' in window && !reducedMotion.matches && revealTargets.length > 0) {
    document.documentElement.classList.add('js-reveal');
    revealTargets.forEach((el) => {
      el.setAttribute('data-reveal', '');
      const parent = el.parentElement;
      const siblings = parent ? Array.from(parent.children).filter((c) => revealTargets.includes(c)) : [el];
      const idx = Math.max(0, siblings.indexOf(el));
      el.style.setProperty('--reveal-delay', `${Math.min(idx * 40, 120)}ms`);
    });

    const revealObserver = new IntersectionObserver(
      (entries, observer) => {
        entries.forEach((entry) => {
          if (!entry.isIntersecting && entry.boundingClientRect.top >= 0) return;
          entry.target.classList.add('is-revealed');
          observer.unobserve(entry.target);
        });
      },
      { rootMargin: '0px 0px -6% 0px', threshold: 0.05 }
    );

    revealTargets.forEach((el) => {
      const rect = el.getBoundingClientRect();
      if (rect.top < window.innerHeight * 0.96) {
        el.classList.add('is-revealed');
      } else {
        revealObserver.observe(el);
      }
    });

    let scrollCheckPending = false;
    window.addEventListener(
      'scroll',
      () => {
        if (scrollCheckPending) return;
        scrollCheckPending = true;
        window.requestAnimationFrame(() => {
          scrollCheckPending = false;
          revealTargets.forEach((el) => {
            if (el.classList.contains('is-revealed')) return;
            if (el.getBoundingClientRect().bottom < 0) {
              el.classList.add('is-revealed');
              revealObserver.unobserve(el);
            }
          });
        });
      },
      { passive: true }
    );

    const onMotionChange = () => {
      if (!reducedMotion.matches) return;
      revealTargets.forEach((el) => el.classList.add('is-revealed'));
      revealObserver.disconnect();
    };
    if (typeof reducedMotion.addEventListener === 'function') {
      reducedMotion.addEventListener('change', onMotionChange, { once: true });
    }
  }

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

  let latestReleaseTag = null;

  function renderReleaseBadge() {
    const badge = document.getElementById('release-badge');
    if (!badge) return;
    if (latestReleaseTag) {
      badge.textContent = t('download.releaseLatest', { tag: latestReleaseTag });
      badge.setAttribute('data-state', 'live');
    } else {
      badge.textContent = t('download.releaseFallback');
    }
  }

  window.addEventListener('skyphone:localechange', () => {
    window.clearTimeout(switchTimer);
    if (demoStage) demoStage.classList.remove('is-switching');
    applyScenario(getScenario(currentScenario), false);
    renderAppStateCaption();
    renderReleaseBadge();
    syncModeGlider();
    syncCopyLabelWidths();
  });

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

      latestReleaseTag = release.tag_name;
      renderReleaseBadge();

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
