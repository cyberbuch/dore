#!/usr/bin/env python3
"""Мок за Paysera callback — изпраща подписан заявка към /webhook/paysera.

Употреба:
    python3 scripts/paysera_mock.py SO261213ABCDEF \
        --password test --app http://127.0.0.1:8091 --amount 12900

При качване на VPS callback адресът трябва да е публичен — задайте
„Публичен адрес (VPS/IP)“ в Настройки → Плащане (или PUBLIC_BASE_URL).
"""
import argparse
import base64
import hashlib
import urllib.error
import urllib.parse
import urllib.request


def main() -> None:
    parser = argparse.ArgumentParser(description="Paysera callback mock")
    parser.add_argument("order", help="Код на поръчката (orderid)")
    parser.add_argument("--password", default="test", help="Project password")
    parser.add_argument("--app", default="http://127.0.0.1:8091", help="Адрес на приложението")
    parser.add_argument("--amount", default="12900", help="Сума в стотинки")
    parser.add_argument("--currency", default="EUR")
    parser.add_argument("--status", default="1", help="1 = платена")
    args = parser.parse_args()

    query = urllib.parse.urlencode(
        {
            "orderid": args.order,
            "status": args.status,
            "amount": args.amount,
            "currency": args.currency,
            "test": "1",
        }
    )
    data = base64.b64encode(query.encode()).decode().replace("+", "_").replace("/", "-")
    ss1 = hashlib.md5((data + args.password).encode()).hexdigest()
    url = args.app.rstrip("/") + "/webhook/paysera?" + urllib.parse.urlencode(
        {"data": data, "ss1": ss1}
    )
    print("POST/GET", url)
    try:
        with urllib.request.urlopen(url, timeout=15) as response:
            print(response.status, response.read().decode())
    except urllib.error.HTTPError as error:
        print("HTTP", error.code, error.read().decode())


if __name__ == "__main__":
    main()
