#!/usr/bin/env python3
"""Tell IndexNow search engines (Bing and others) that the site's pages changed (spec 126 R7).

Sends only the public URLs of the published sitemap.xml. The key is public by design: the
protocol proves ownership by finding it at the site root (https://www.indexnow.org/documentation).
"""
import json
from pathlib import Path
import sys
import urllib.request
from urllib.parse import urlsplit
import xml.etree.ElementTree as ET

ENDPOINT = "https://api.indexnow.org/indexnow"
LOC = "{http://www.sitemaps.org/schemas/sitemap/0.9}loc"


def payload(site):
    """Build the request from the published tree, refusing anything off this host."""
    urls = [loc.text for loc in ET.parse(Path(site) / "sitemap.xml").iter(LOC)]
    keys = sorted(Path(site).glob("indexnow-*.txt"))
    if not urls or len(keys) != 1:
        raise ValueError("expected sitemap URLs and exactly one IndexNow key file")
    home = urlsplit(urls[0])
    if any(urlsplit(url)[:2] != ("https", home.netloc) for url in urls):
        raise ValueError("sitemap mixes hosts or schemes")
    return {"host": home.netloc, "key": keys[0].read_text().strip(),
            "keyLocation": f"https://{home.netloc}/{keys[0].name}", "urlList": urls}


def main(site):
    request = urllib.request.Request(
        ENDPOINT, data=json.dumps(payload(site)).encode(),
        headers={"Content-Type": "application/json; charset=utf-8"})
    with urllib.request.urlopen(request, timeout=20) as response:
        print(f"IndexNow answered {response.status}")


if __name__ == "__main__":
    main(sys.argv[1])
