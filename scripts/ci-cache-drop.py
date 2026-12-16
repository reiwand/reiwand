#!/usr/bin/env python3
import json
import os
import sys
import urllib.parse
import urllib.request


def call(method, path):
    api = os.environ.get("GITHUB_API_URL", "https://api.github.com")
    request = urllib.request.Request(api + path, method=method)
    request.add_header("Authorization", "Bearer " + os.environ["GH_TOKEN"])
    request.add_header("Accept", "application/vnd.github+json")
    with urllib.request.urlopen(request, timeout=30) as reply:
        body = reply.read()
    return json.loads(body) if body else None


def main(prefix):
    repo, ref = os.environ["GITHUB_REPOSITORY"], os.environ["GITHUB_REF"]
    query = urllib.parse.urlencode({"key": prefix, "ref": ref, "per_page": 100})
    for cache in call("GET", f"/repos/{repo}/actions/caches?{query}")["actions_caches"]:
        if cache["key"].startswith(prefix) and cache["ref"] == ref:
            call("DELETE", f"/repos/{repo}/actions/caches/{cache['id']}")
            print(f"deleted {cache['key']} ({cache['size_in_bytes'] / 1e9:.2f} GB)")


if __name__ == "__main__":
    try:
        main(sys.argv[1])
    except Exception as error:
        print(f"::warning::older caches of {sys.argv[1]} were not deleted: {error}")
