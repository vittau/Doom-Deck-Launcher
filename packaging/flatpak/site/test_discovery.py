"""Discovery files, structured data and image delivery contracts (spec 083)."""
import contextlib
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import re
import subprocess
import tempfile
import unittest
from unittest.mock import patch
from urllib.parse import urlsplit
import xml.etree.ElementTree as ET

from test_render import APP_ID, BASE, ROOT, Document, renderer

IMAGES = ROOT / "packaging/flatpak/site/images"
MANIFEST = IMAGES / "manifest.json"
SITEMAP_NS = {"s": "http://www.sitemaps.org/schemas/sitemap/0.9"}
GENERATOR_SPEC = importlib.util.spec_from_file_location(
    "generate_site_images", ROOT / "scripts/flatpak/generate-site-images.py")
images = importlib.util.module_from_spec(GENERATOR_SPEC)
GENERATOR_SPEC.loader.exec_module(images)
SCREENSHOTS = ("discover", "home", "play-setup", "mapset-detail", "audio-settings")


def text_content(html):
    """Visible text only: markup, script bodies and entities resolved, whitespace collapsed."""
    from html import unescape
    without_script = re.sub(r"(?is)<script\b.*?</script>", " ", html)
    without_style = re.sub(r"(?is)<style\b.*?</style>", " ", without_script)
    return re.sub(r"\s+", " ", unescape(re.sub(r"(?s)<[^>]+>", " ", without_style))).strip()


class DiscoveryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.out = Path(self.temp.name)

    def render(self, **overrides):
        args = dict(output=self.out, version="1.2.3-rc.4", published="2026-10-21",
                    app_id=APP_ID, site_base=BASE)
        args.update(overrides)
        renderer.render(**args)
        return (self.out / "index.html").read_text()

    def structured_data(self, text):
        blocks = re.findall(r'<script type="application/ld\+json">(.*?)</script>', text, re.DOTALL)
        self.assertEqual(len(blocks), 1, "exactly one JSON-LD block")
        return json.loads(blocks[0])

    def test_robots_is_policy_neutral_and_declares_the_canonical_sitemap(self):
        self.render()
        robots = (self.out / "robots.txt").read_text()
        self.assertEqual(robots, (
            "# DoomDeckLauncher project website\n"
            "User-agent: *\n"
            "Allow: /\n"
            "Disallow: /repo/\n"
            "\n"
            f"Sitemap: {BASE}/sitemap.xml\n"))
        # No crawler is singled out: the policy is the wildcard group only.
        self.assertEqual(robots.count("User-agent:"), 1)
        self.assertEqual(robots.count("Disallow:"), 1)
        for named in ("GPTBot", "ClaudeBot", "PerplexityBot", "Google-Extended",
                      "OAI-SearchBot", "CCBot", "bingbot", "Googlebot"):
            self.assertNotIn(named, robots)
        # The file follows SITE_BASE rather than a baked-in host.
        self.render(site_base="https://example.com/project")
        moved = (self.out / "robots.txt").read_text()
        self.assertIn("Sitemap: https://example.com/project/sitemap.xml\n", moved)
        self.assertNotIn(BASE, moved)

    def test_sitemap_lists_every_page_without_invented_lastmod(self):
        self.render()
        text = (self.out / "sitemap.xml").read_text()
        self.assertTrue(text.startswith('<?xml version="1.0" encoding="UTF-8"?>\n'))
        root = ET.fromstring(text)
        self.assertEqual(root.tag, f"{{{SITEMAP_NS['s']}}}urlset")
        urls = root.findall("s:url", SITEMAP_NS)
        locs = [url.findtext("s:loc", namespaces=SITEMAP_NS) for url in urls]
        self.assertEqual(locs, [f"{BASE}/", *(f"{BASE}/guides/{slug}/" for slug in renderer.GUIDES),
                                f"{BASE}/assets/credits.html"])
        for url in urls:
            self.assertEqual(len(list(url)), 1, "only <loc>; no optional lastmod is invented")
            self.assertIsNone(url.find("s:lastmod", SITEMAP_NS))
        # Each listed URL is a real rendered page, and all stay indexable.
        for loc in locs:
            relative = urlsplit(loc).path.lstrip("/")
            if not relative or relative.endswith("/"):
                relative += "index.html"
            page = self.out / relative
            self.assertTrue(page.is_file(), loc)
            self.assertNotRegex(page.read_text(), r'(?i)<meta[^>]+name="robots"[^>]+noindex')

    def test_structured_data_uses_only_facts_visible_on_the_page(self):
        text = self.render()
        data = self.structured_data(text)
        nodes = {node["@type"]: node for node in data["@graph"]}
        self.assertEqual(set(nodes), {"WebSite", "SoftwareApplication"})
        site = nodes["WebSite"]
        self.assertEqual(site["name"], "DoomDeckLauncher")
        self.assertEqual(site["alternateName"], ["DDL", "Doom Deck Launcher"])
        self.assertEqual(site["url"], f"{BASE}/")
        app = nodes["SoftwareApplication"]
        self.assertEqual(app["name"], "DoomDeckLauncher")
        self.assertEqual(app["applicationCategory"], "GameApplication")
        self.assertEqual(app["operatingSystem"], "Linux")
        self.assertEqual(app["offers"], {"@type": "Offer", "price": 0,
                                        "priceCurrency": "USD"})
        self.assertTrue(app["isAccessibleForFree"])
        self.assertEqual(app["license"], "https://spdx.org/licenses/GPL-3.0-or-later.html")
        self.assertEqual(app["downloadUrl"], f"{BASE}/{APP_ID}.flatpakref")
        visible = text_content(text)
        for claim in ("an x86-64 Linux device, such as a Steam Deck, and legally owned DOOM "
                      "base-game files (IWADs)",
                      "never bundles or downloads commercial base games",
                      "GPL-3.0-or-later", "DSDA-Doom", "free, open-source"):
            self.assertIn(claim, visible)
        # Spec 126: any x86-64 Linux device, with owned IWADs.
        self.assertEqual(app["softwareRequirements"],
                         "An x86-64 Linux device, such as a Steam Deck, and legally owned DOOM "
                         "base-game files (IWADs). "
                         "DoomDeckLauncher never bundles or downloads commercial base games.")
        # Truth guard: no ratings, reviews, author, publisher or organization.
        for node in data["@graph"]:
            for forbidden in ("aggregateRating", "ratingValue", "review", "author",
                              "publisher", "organization", "brand"):
                self.assertNotIn(forbidden, node)
        self.assertNotIn("Windows", json.dumps(nodes))
        self.assertNotIn("macOS", json.dumps(nodes))
        self.assertNotIn("Windows", app["operatingSystem"])
        # The canonical URL agrees across metadata and structured data.
        canonical = [a["href"] for tag, a in Document(text).elements
                     if tag == "link" and a.get("rel") == "canonical"]
        self.assertEqual(canonical, [site["url"]])

    def test_structured_data_survives_unsafe_generated_values(self):
        text = self.render(site_base='https://example.com/a"quoted</script>&x')
        data = self.structured_data(text)
        self.assertEqual(data["@graph"][0]["url"], 'https://example.com/a"quoted</script>&x/')
        block = re.search(r'<script type="application/ld\+json">(.*?)</script>', text,
                          re.DOTALL).group(1)
        self.assertNotIn("</script>", block)
        # Only the five real script closures remain (Google tag loader, inline tag
        # config, JSON-LD, the click handler of spec 085 and the motion file of spec 127).
        self.assertEqual(text.count("</script>"), 5)
        self.assertIn("\\u003c/script\\u003e", text)
        # HTML attributes keep their entity escaping.
        self.assertIn('https://example.com/a&quot;quoted', text)

    def test_social_metadata_names_site_locale_and_image_type(self):
        text = self.render()
        doc = Document(text)
        meta = {}
        for tag, attrs in doc.elements:
            if tag == "meta":
                meta[attrs.get("property") or attrs.get("name")] = attrs.get("content")
        self.assertEqual(meta["og:site_name"], "DoomDeckLauncher")
        self.assertEqual(meta["og:locale"], "en_US")
        self.assertEqual(meta["og:image:type"], "image/png")
        social = self.out / "assets/social-preview.png"
        self.assertEqual(social.read_bytes()[:8], b"\x89PNG\r\n\x1a\n")
        self.assertEqual((int.from_bytes(social.read_bytes()[16:20], "big"),
                          int.from_bytes(social.read_bytes()[20:24], "big")), (1280, 640))
        self.assertEqual(meta["og:image:width"], "1280")
        self.assertEqual(meta["og:image:height"], "640")
        self.assertIn("DoomDeckLauncher", meta["twitter:title"])
        self.assertIn("Steam Deck", meta["twitter:title"])
        self.assertIn("free, open-source", meta["twitter:description"])
        for key in ("og:title", "og:description", "og:url", "og:image"):
            self.assertTrue(meta.get(key), key)

    def test_credits_page_has_description_and_self_canonical_and_stays_indexable(self):
        self.render()
        text = (self.out / "assets/credits.html").read_text()
        doc = Document(text)
        meta = {attrs.get("name"): attrs.get("content") for tag, attrs in doc.elements
                if tag == "meta" and attrs.get("name")}
        self.assertIn("Credits and licenses", meta["description"])
        self.assertGreaterEqual(len(meta["description"]), 80)
        self.assertLessEqual(len(meta["description"]), 200)
        canonical = [a["href"] for tag, a in doc.elements
                     if tag == "link" and a.get("rel") == "canonical"]
        self.assertEqual(canonical, [f"{BASE}/assets/credits.html"])
        self.assertNotIn("noindex", text)
        sitemap = ET.fromstring((self.out / "sitemap.xml").read_text())
        self.assertIn(canonical[0], [loc.text for loc in sitemap.iter(
            f"{{{SITEMAP_NS['s']}}}loc")])

    def test_branded_404_is_small_noindex_and_self_contained(self):
        self.render()
        text = (self.out / "404.html").read_text()
        self.assertLess(len(text.encode()), 5000)
        self.assertIn('<meta name="robots" content="noindex, follow">', text)
        self.assertNotIn("<script", text)
        doc = Document(text)
        links = {a.get("href") for tag, a in doc.elements if tag == "a"}
        self.assertIn(f"{BASE}/", links)
        self.assertIn(f"{BASE}/assets/credits.html", links)
        styles = [a["href"] for tag, a in doc.elements
                  if tag == "link" and a.get("rel") == "stylesheet"]
        digest = hashlib.sha256((self.out / "assets/style.css").read_bytes()).hexdigest()[:16]
        # Absolute URLs: GitHub Pages keeps the missing path in the address bar.
        self.assertEqual(styles, [f"{BASE}/assets/style.css?v={digest}"])

    def test_webp_derivatives_are_current_and_cache_versioned(self):
        self.render()
        with contextlib.redirect_stdout(io.StringIO()) as report:
            self.assertEqual(images.check(), 0)
        self.assertIn("WebP derivatives", report.getvalue())
        manifest = json.loads(MANIFEST.read_text())
        for name, source in manifest["sources"].items():
            path = ROOT / source["path"]
            self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), source["sha256"], name)
            self.assertEqual(images.png_size(path), (source["width"], source["height"]))
            # The shared README/source PNG is copied unchanged by the renderer.
            self.assertEqual((self.out / "assets" / name).read_bytes(), path.read_bytes(), name)
        for name, entry in manifest["derivatives"].items():
            path = IMAGES / name
            self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), entry["sha256"], name)
            self.assertEqual(images.webp_size(path), (entry["width"], entry["height"]), name)
            self.assertEqual(path.stat().st_size, entry["bytes"], name)
            self.assertIn(entry["source"], manifest["sources"])
            self.assertLessEqual(entry["width"], manifest["sources"][entry["source"]]["width"])
        self.assertEqual(set(manifest["derivatives"]),
                         {f"{name}-{width}.webp" for name in SCREENSHOTS
                          for width in (640, 960, 1280)})

    def test_stale_derivative_manifest_is_rejected(self):
        manifest = json.loads(MANIFEST.read_text())
        manifest["sources"]["home.png"]["sha256"] = "0" * 64
        manifest["derivatives"]["home-960.webp"]["sha256"] = "1" * 64
        with tempfile.TemporaryDirectory() as directory:
            stale = Path(directory) / "manifest.json"
            stale.write_text(json.dumps(manifest))
            with patch.object(images, "MANIFEST", stale), \
                    contextlib.redirect_stdout(io.StringIO()), \
                    contextlib.redirect_stderr(io.StringIO()) as errors:
                self.assertEqual(images.check(), 1)
        self.assertIn("rerun the generator", errors.getvalue())

    def test_picture_elements_deliver_responsive_webp_with_png_fallbacks(self):
        text = self.render()
        doc = Document(text)
        manifest = json.loads(MANIFEST.read_text())
        checked, scene = set(), set()
        for tag, attrs in doc.elements:
            srcset = attrs.get("srcset")
            if not srcset:
                continue
            # Screenshots are <picture>; the scene layers and the Deck are plain <img>.
            self.assertIn(tag, ("source", "img"))
            if tag == "source":
                self.assertEqual(attrs.get("type"), "image/webp")
            phone = "-phone.webp" in srcset
            self.assertTrue(phone or attrs.get("sizes"))
            for candidate in srcset.split(","):
                url, _, descriptor = candidate.strip().partition(" ")
                self.assertTrue(phone or descriptor.endswith("w"))
                path, _, query = url.partition("?")
                local = self.out / path
                self.assertTrue(local.is_file(), path)
                digest = hashlib.sha256(local.read_bytes()).hexdigest()[:16]
                self.assertEqual(query, f"v={digest}", path)
                (checked if tag == "source" and "-phone" not in path else scene).add(local.name)
        self.assertEqual(checked, set(manifest["derivatives"]))
        self.assertEqual(scene - {"apse-phone.webp", "nave-phone.webp"}, {f"{name}-{width}.webp" for name, width in (
            ("apse", 1280), ("apse", 2560), ("nave", 1280), ("nave", 2560), ("deck", 1100), ("deck", 2200))})
        for tag, attrs in doc.elements:
            if tag != "img" or ".png?v=" not in attrs.get("src", ""):
                continue
            path = attrs["src"].partition("?")[0]
            self.assertEqual(attrs["width"], str(images.png_size(self.out / path)[0]))
            self.assertEqual(attrs["height"], str(images.png_size(self.out / path)[1]))
            self.assertTrue(attrs.get("alt", "").strip())
        # Above the fold: the apse, the Deck and its first screen load eagerly with high
        # priority; the four other screenshots and the closing scene stay lazy.
        eager = [(attrs["src"], attrs.get("fetchpriority")) for tag, attrs in doc.elements
                 if tag == "img" and attrs.get("fetchpriority") == "high"]
        self.assertEqual([path.partition("?")[0] for path, _ in eager],
                         ["assets/apse-2560.webp", "assets/discover.png", "assets/deck-2200.webp"])
        lazy = [attrs["src"] for tag, attrs in doc.elements
                if tag == "img" and attrs.get("loading") == "lazy"]
        self.assertEqual(len([path for path in lazy if ".png" in path]), 4)
        self.assertEqual(len(lazy), 6)
        self.assertTrue(all(attrs.get("decoding") == "async" for tag, attrs in doc.elements
                            if tag == "img" and attrs.get("loading") == "lazy"
                            and ".png" in attrs["src"]))
        # Full-size anchors still open the untouched PNG originals.
        anchors = [attrs["href"].partition("?")[0] for tag, attrs in doc.elements
                   if tag == "a" and ".png?v=" in attrs.get("href", "")]
        for path in anchors:
            self.assertTrue((self.out / path).is_file(), path)
        self.assertEqual(len(anchors), 5)

    def test_page_only_allowlist_accepts_discovery_and_derivative_files(self):
        workflow = (ROOT / ".github/workflows/project-site.yml").read_text()
        pattern = re.search(r'case "\$path" in\n\s+(index\.html\|[^\n]+)\) ;;', workflow).group(1)
        script = ('while IFS= read -r path; do\n'
                  f'  case "$path" in {pattern}) ;;\n'
                  '  *) echo "rejected: $path"; exit 1 ;;\n'
                  '  esac\n'
                  'done\n')
        accepted = ("index.html\nrobots.txt\nsitemap.xml\nllms.txt\n404.html\nCNAME\n"
                    "assets/home.webp\nassets/hero-1920.webp\n"
                    "guides/play-doom-wads-steam-deck/index.html\n")
        result = subprocess.run(["bash", "-c", script], input=accepted, text=True,
                                capture_output=True)
        self.assertEqual(result.returncode, 0, result.stdout)
        for rejected in ("repo/summary", ".nojekyll", "ddl.flatpakrepo",
                         f"{APP_ID}.flatpakref", "robots.txt.bak"):
            result = subprocess.run(["bash", "-c", script], input=rejected + "\n",
                                    text=True, capture_output=True)
            self.assertEqual(result.returncode, 1, rejected)

    def test_questions_and_product_description_do_not_depend_on_javascript(self):
        text = self.render()
        without_scripts = re.sub(r"(?is)<script\b.*?</script>", "", text)
        for phrase in ("Questions, answered.", "What is DoomDeckLauncher?",
                       "Is it free, and what is the license?", "Which source port does it use?",
                       "How do installation and updates work?", "Is it made for Steam Deck?",
                       "Does it work on other Linux handhelds and PCs?",
                       "No commercial base game is bundled or downloaded"):
            self.assertIn(phrase, without_scripts)

    def test_llms_txt_summarises_the_site_accurately(self):
        self.render()
        text = (self.out / "llms.txt").read_text()
        self.assertTrue(text.startswith("# DoomDeckLauncher (DDL)\n"))
        self.assertNotIn("@@", text)
        for url in (f"{BASE}/", f"{BASE}/assets/credits.html"):
            self.assertIn(url, text)
        for claim in ("free, open-source, controller-first launcher",
                      "never\n> bundles or downloads commercial base games",
                      "legally\n> owned DOOM base-game files (IWADs)",
                      "not a\n  Flathub listing",
                      "No Windows or macOS builds are published. There is no ARM build.",
                      "other x86-64 Linux handhelds",
                      "supported but not tested by the project yet",
                      "GPL-3.0-or-later",
                      "https://github.com/vittau/Doom-Deck-Launcher"):
            self.assertIn(claim, text)
        self.assertNotIn("rank", text.lower())
        # The local links are real rendered pages, and the file follows SITE_BASE.
        for url in (f"{BASE}/", f"{BASE}/assets/credits.html"):
            relative = urlsplit(url).path.lstrip("/") or "index.html"
            self.assertTrue((self.out / relative).is_file(), url)
        self.render(site_base="https://example.com/project")
        moved = (self.out / "llms.txt").read_text()
        self.assertIn("https://example.com/project/", moved)
        self.assertNotIn(BASE, moved)

    def test_guides_are_self_canonical_linked_and_described(self):
        home = self.render()
        llms = (self.out / "llms.txt").read_text()
        self.assertEqual({path.stem for path in (renderer.SITE / "guides").glob("*.html")},
                         set(renderer.GUIDES))
        for slug, (title, description) in renderer.GUIDES.items():
            with self.subTest(slug=slug):
                text = (self.out / "guides" / slug / "index.html").read_text()
                url = f"{BASE}/guides/{slug}/"
                doc = Document(text)
                self.assertEqual([a["href"] for tag, a in doc.elements
                                  if tag == "link" and a.get("rel") == "canonical"], [url])
                self.assertEqual(len([1 for tag, _ in doc.elements if tag == "h1"]), 1)
                meta = {a.get("name"): a.get("content") for tag, a in doc.elements if tag == "meta"}
                self.assertEqual(meta["description"], description)
                self.assertTrue(80 <= len(description) <= 170, len(description))
                self.assertLessEqual(len(title), 60)
                self.assertIn(f'href="guides/{slug}/"', home)
                self.assertIn(url, llms)

    def test_no_page_says_the_deck_is_untested_or_claims_other_hardware_tests(self):
        """Spec 126 R1/R2: one device tested, others supported."""
        self.render()
        for page in self.out.rglob("*.html"):
            visible = text_content(page.read_text())
            self.assertNotIn("still need testing", visible, page)
            self.assertNotIn("validation is still in progress", visible, page)
        linux = text_content((self.out / "guides/doom-wads-steamos-linux/index.html").read_text())
        for claim in ("any x86-64 Linux handheld or PC", "Supported, not tested by us yet",
                      "Flatpak 1.16 or newer", "glibc 2.34 or newer", "No build available"):
            self.assertIn(claim, linux)

    def test_guides_never_cover_catalog_mapsets(self):
        """D-048: no third-party content pages; guides do not name a catalog mapset."""
        self.render()
        titles = {match.group(1) for path in (ROOT / "catalog").glob("*.toml")
                  if (match := re.search(r'^title = "(.+)"$', path.read_text(), re.M))}
        self.assertGreater(len(titles), 100)
        # Short or common-word titles would match ordinary prose.
        titles = {title for title in titles if len(title) > 9}
        for slug in renderer.GUIDES:
            visible = text_content((self.out / "guides" / slug / "index.html").read_text())
            self.assertEqual([title for title in titles if title in visible], [], slug)

    def test_motion_is_decoration_only(self):
        """Spec 127: content, screenshots and links never depend on the motion file."""
        text = self.render()
        without_scripts = re.sub(r"(?is)<script\b.*?</script>", "", text)
        for name in SCREENSHOTS:
            self.assertEqual(without_scripts.count(f'href="assets/{name}.png?v='), 1, name)
        self.assertEqual(without_scripts.count('class="tour-step"'), 5)
        self.assertEqual(len(re.findall(r'<script[^>]+src="assets/site\.js\?v=[0-9a-f]{16}" defer>', text)), 1)
        script = (self.out / "assets/site.js").read_text()
        for forbidden in ("http", "fetch(", "gtag", "cookie", "localStorage", "innerHTML", "eval("):
            self.assertNotIn(forbidden, script)
        self.assertIn("prefers-reduced-motion: reduce", script)
        css = (renderer.SITE / "style.css").read_text()
        reduced = css[css.index("@media (prefers-reduced-motion: reduce)"):]
        self.assertIn("animation: none !important", reduced)
        # Scroll-linked motion is an enhancement: nothing is hidden where it is unsupported.
        self.assertGreater(css.index("animation: rise"), css.index("@supports (animation-timeline: view())"))

    def test_indexnow_sends_only_sitemap_urls_with_the_served_key(self):
        self.render()
        module_spec = importlib.util.spec_from_file_location(
            "indexnow", ROOT / "scripts/flatpak/indexnow.py")
        indexnow = importlib.util.module_from_spec(module_spec)
        module_spec.loader.exec_module(indexnow)
        key = renderer.INDEXNOW_KEY
        self.assertRegex(key, r"^[A-Za-z0-9-]{8,128}$")
        data = indexnow.payload(self.out)
        self.assertEqual(data["host"], "doomdecklauncher.com")
        self.assertEqual(data["key"], key)
        self.assertEqual(data["keyLocation"], f"{BASE}/{key}.txt")
        self.assertEqual(len(data["urlList"]), 2 + len(renderer.GUIDES))
        sitemap = self.out / "sitemap.xml"
        sitemap.write_text(sitemap.read_text().replace(f"{BASE}/assets", "https://example.com/assets"))
        with self.assertRaises(ValueError):
            indexnow.payload(self.out)

    def test_a_removed_guide_leaves_the_published_site(self):
        self.render()
        stale = self.out / "guides/old/index.html"
        stale.parent.mkdir()
        stale.write_text("old")
        renderer.refresh(self.out, APP_ID, BASE)
        self.assertFalse(stale.exists())

    def test_css_minifier_preserves_strings_calculations_and_selectors(self):
        css = """
    /* drop me */
    .a > .b, .c { content: "a  b"; width: calc(100% - 40px);
      background: url("x y.png"); }
    @media (max-width: 720px) { .d:not(.e) { color: red; } }
    """
        self.assertEqual(
            renderer.minify_css(css),
            '.a>.b,.c{content:"a  b";width:calc(100% - 40px);'
            'background:url("x y.png");}'
            '@media (max-width: 720px){.d:not(.e){color:red;}}\n')

    def test_rendered_stylesheet_is_minified_without_losing_tokens(self):
        self.render()
        source = (renderer.SITE / "style.css").read_text()
        output = (self.out / "assets/style.css").read_text()
        self.assertNotIn("/*", output)
        self.assertEqual(output.count("\n"), 1, "one minified line")
        self.assertLess(len(output.encode()), len(source.encode()))
        for kept in (":focus-visible", "prefers-reduced-motion", "@font-face",
                     "calc(100% - 40px)", 'url("Barlow-Regular.woff2")',
                     'url("Cookie-Regular.woff2")', "@media (max-width: 720px)"):
            self.assertIn(kept, output)

        def tokens(text):
            """Everything except comments and whitespace outside strings."""
            result, index, quote = [], 0, None
            while index < len(text):
                char = text[index]
                if quote:
                    if char == "\\" and index + 1 < len(text):
                        result.append(text[index:index + 2])
                        index += 2
                        continue
                    result.append(char)
                    if char == quote:
                        quote = None
                    index += 1
                    continue
                if char in "\"'":
                    quote = char
                    result.append(char)
                    index += 1
                    continue
                if char == "/" and text[index:index + 2] == "/*":
                    index = text.find("*/", index + 2) + 2
                    continue
                if not char.isspace():
                    result.append(char)
                index += 1
            return "".join(result)

        self.assertEqual(tokens(source), tokens(output))

    def test_refresh_regenerates_discovery_files_and_keeps_release_metadata(self):
        self.render(version="0.0.9-focus", published="2026-10-20")
        (self.out / "robots.txt").write_text("stale")
        (self.out / "sitemap.xml").write_text("stale")
        renderer.refresh(self.out, APP_ID, BASE)
        self.assertEqual((self.out / "robots.txt").read_text(),
                         renderer.robots_txt(BASE))
        self.assertEqual((self.out / "sitemap.xml").read_text(),
                         renderer.sitemap_xml(BASE))
        self.assertIn("v0.0.9-focus", (self.out / "index.html").read_text())


if __name__ == "__main__":
    unittest.main()
