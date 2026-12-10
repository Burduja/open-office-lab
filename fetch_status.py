"""Print the HTTP status of the URLs given on the command line."""

import sys

import requests


def status_of(url: str) -> int:
    return requests.get(url, timeout=10).status_code


if __name__ == "__main__":
    for url in sys.argv[1:] or ["https://example.org"]:
        print(f"{url}: {status_of(url)}")
