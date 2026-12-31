// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//
// Run by Phosphor Search in a world of its own, apart from the page's scripts, when
// Phosphor Local AI asks for a search or a page. Only reads. Returns one JSON string.
// KIND is "search" or "read"; LIMIT is how many results.
(function (KIND, LIMIT) {
  const clean = (s) => (s || "").replace(/\s+/g, " ").trim();
  const text = (e) => (e ? clean(e.innerText || e.textContent) : "");
  const body = document.body;
  const all = body ? (body.innerText || "") : "";
  const out = { kind: KIND, url: location.href, title: clean(document.title), check: false, results: [], text: "", len: all.length, head: clean(all.slice(0, 400)) };

  // Is the site asking whether a person is there? Phosphor Search never answers that for a model.
  const start = (out.title + " " + clean(all.slice(0, 2000))).toLowerCase();
  const signs = [
    "unusual traffic", "are you a robot", "not a robot", "verify you are human", "verify you're human", "verify that you are human",
    "prove you are human", "prove you're human", "confirm you are human", "confirm you're a human", "captcha", "bot check", "automated queries", "automated requests",
    "complete the following challenge", "checking your browser", "checking if the site connection is secure", "just a moment",
    "enable javascript and cookies to continue", "select all squares", "press and hold", "are you human", "robot check",
  ];
  const boxes = 'iframe[src*="recaptcha"],iframe[src*="hcaptcha"],iframe[src*="turnstile"],iframe[src*="captcha"],iframe[title*="captcha" i],' +
    ".g-recaptcha,.h-captcha,.cf-turnstile,#captcha-form,#captcha,form[action*='/sorry'],#challenge-form,#px-captcha," +
    ".anomaly-modal__modal,[data-testid='anomaly-modal'],form#challenge-form";
  if (document.querySelector(boxes)) out.check = true;
  if (/\/sorry\/|\/captcha|\/challenge|\/sp\/captcha/i.test(location.pathname)) out.check = true;
  if (all.length < (KIND === "read" ? 1200 : 2500) && signs.some((w) => start.includes(w))) out.check = true;

  if (KIND === "read") {
    const main = ["article", "main", "[role=main]", "#content", "#main"].map((s) => document.querySelector(s)).find((e) => e && (e.innerText || "").length > 600);
    // innerText leaves out what a page hides from people, so text hidden for machines only is not read either.
    out.text = ((main || body || {}).innerText || "").slice(0, 60000);
    return JSON.stringify(out);
  }

  const host = location.hostname;
  const site = host.split(".").slice(-2).join(".");
  const seen = new Set();
  const unwrap = (href) => {
    try {
      const u = new URL(href, location.href);
      if (!/^https?:$/.test(u.protocol)) return null;
      // Sites that send clicks through themselves first: take the address the link is really for.
      let to = null;
      if (u.hostname.endsWith("duckduckgo.com") && u.pathname.startsWith("/l/")) to = u.searchParams.get("uddg");
      const google = /(^|\.)google\./.test(u.hostname);
      if (google && u.pathname === "/url") to = u.searchParams.get("q") || u.searchParams.get("url");
      if (to) {
        try {
          const real = new URL(to);
          if (/^https?:$/.test(real.protocol) && real.hostname !== host && !real.hostname.endsWith("." + site)) return real.href;
        } catch (e) { /* not an address: Google now hides it. Fall through. */ }
      }
      if (u.hostname === host || u.hostname.endsWith("." + site)) {
        // The search site's own pages are not results. Google's sealed links are: the real
        // address isn't anywhere in the page, so the link through Google is all there is.
        return google && (u.pathname === "/goto" || u.pathname === "/url") ? u.href : null;
      }
      return u.href;
    } catch (e) {
      return null;
    }
  };
  // The piece of the page that belongs to one result: the largest thing around the title
  // that still holds only this one title.
  const around = (h, title) => {
    let best = null;
    let e = h.parentElement;
    for (let i = 0; i < 10 && e && e !== body; i++, e = e.parentElement) {
      if (e.querySelectorAll("h2, h3").length > 1) break;
      const n = text(e).length;
      if (n > 1600) break;
      if (n >= title.length + 50) best = e;
    }
    return best;
  };
  const add = (a, titleEl, snippetEl) => {
    if (!a || out.results.length >= LIMIT * 3) return;
    const url = unwrap(a.getAttribute("href") || "");
    const title = text(titleEl || a);
    if (!url || !title || seen.has(url)) return;
    const block = around(titleEl || a, title);
    let excerpt = text(snippetEl);
    if (!excerpt && block) excerpt = clean(text(block).replace(title, ""));
    const r = { title: title.slice(0, 300), url: url, text: excerpt.slice(0, 600) };
    // Where a link goes through the search site, the page's own line about where it leads.
    if (new URL(url).hostname.endsWith(site) && block) r.shown = text(block.querySelector("cite")).slice(0, 200);
    seen.add(url);
    out.results.push(r);
  };
  const q = (root, sel) => { try { return sel ? root.querySelector(sel) : null; } catch (e) { return null; } };
  const qa = (sel) => { try { return document.querySelectorAll(sel); } catch (e) { return []; } };

  // The sites Phosphor Search knows. Markup changes; the general rule below catches what these miss.
  const known = [
    { item: ".result.results_links, .result.web-result", link: "a.result__a", text: ".result__snippet" },                          // DuckDuckGo, plain page
    { item: "article[data-testid='result']", link: "a[data-testid='result-title-a']", text: "[data-result='snippet']" },            // DuckDuckGo
    { item: ".w-gl__result, .result, section.w-gl .result", link: "a.result-title, a.w-gl__result-title, a.result-link", title: "h2, h3", text: "p.description, .w-gl__description" }, // Startpage
    { item: "#results .snippet[data-type='web'], #results div.snippet", link: "a[href^='http']", title: ".title, .heading-serpresult", text: ".snippet-description, .snippet-content, .generic-snippet" }, // Brave Search
    { item: "ul.results-standard > li", link: "a.title, h2 a", text: "p.s" },                                                         // Mojeek
    { item: "#urls article.result, article.result", link: "h3 a, a.url_header", title: "h3", text: "p.content" },                    // SearXNG
  ];
  for (const k of known) {
    for (const item of qa(k.item)) {
      if (item.closest(".result--ad, [data-testid='ad'], #tads, #bottomads, .ads, .ad")) continue;
      const a = q(item, k.link);
      add(a, k.title ? (q(item, k.title) || a) : a, q(item, k.text));
    }
    if (out.results.length >= 3) break;
  }
  // The general rule: a link that holds a heading, or sits in one, is a result.
  if (out.results.length < 3) {
    for (const h of qa("main h2, main h3, #main h2, #main h3, #links h2, #results h2, #results h3, [role=main] h2, [role=main] h3, h2, h3")) {
      if (h.closest("nav, header, footer, aside, form")) continue;
      const a = h.querySelector("a[href]") || h.closest("a[href]");
      add(a, h, null);
    }
  }
  out.results = out.results.slice(0, LIMIT);
  return JSON.stringify(out);
})
