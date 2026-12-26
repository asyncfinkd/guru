#!/usr/bin/env python3
"""Inventory the committed React and OpenAPI reference at a specific revision."""

import argparse
import collections
import io
import json
import re
import subprocess
import tarfile


HTTP_METHODS = {"get", "put", "post", "delete", "options", "head", "patch", "trace"}
OPENAPI = "packages/api-client/openapi.json"
CLIENT = "packages/api-client/src/schema.d.ts"
LOCALE = "packages/content/locales/ru.json"
WEB = "apps/web/"
SRC = WEB + "src/"


def git(*args):
    return subprocess.check_output(["git", *args])


def snapshot(revision):
    commit = git("rev-parse", f"{revision}^{{commit}}").decode().strip()
    archive = git("archive", commit, "apps/web", OPENAPI, CLIENT, LOCALE)
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        files = {
            member.name: tar.extractfile(member).read()
            for member in tar
            if member.isfile()
        }
    contract = json.loads(files[OPENAPI])
    operations = {
        (path, method): operation
        for path, item in contract["paths"].items()
        for method, operation in item.items()
        if method in HTTP_METHODS
    }
    ids = [operation["operationId"] for operation in operations.values()]
    client_ids = set(re.findall(r'operations\["([^"]+)"\]', files[CLIENT].decode("utf-8")))
    if len(set(ids)) != len(operations) or set(ids) != client_ids:
        raise ValueError(f"Operation IDs are duplicated or differ from the TS client at {commit}")
    return commit, files, contract, operations


def kind(path):
    if not path.startswith(SRC):
        return "browser" if path.startswith(WEB + "e2e/") else "build"
    if path.endswith(".d.ts"):
        return "declaration"
    if path.endswith((".test.ts", ".test.tsx")):
        return "test"
    if path.endswith((".ts", ".tsx", ".css")):
        return "source"
    return "asset"


def leaf_count(value):
    if isinstance(value, dict):
        return sum(leaf_count(child) for child in value.values())
    # Translation arrays are one dictionary key, as in the initial PLAN.MD count.
    return 1


def if_match(operation):
    return sum(
        param.get("name", "").lower() == "if-match"
        for param in operation.get("parameters", [])
    )


def metrics(data):
    _, files, contract, operations = data
    source = [body.decode("utf-8") for path, body in files.items() if path.startswith(WEB) and kind(path) == "source"]
    tests = [body.decode("utf-8") for path, body in files.items() if path.startswith(WEB) and kind(path) == "test"]
    schemas = contract["components"]["schemas"]
    return {
        "Web source files": len(source),
        "Web source lines": sum(len(body.splitlines()) for body in source),
        "Web test files": len(tests),
        "Web test lines": sum(len(body.splitlines()) for body in tests),
        "Source files containing useQuery": sum("useQuery" in body for body in source),
        "Source files containing useMutation": sum("useMutation" in body for body in source),
        "OpenAPI version": contract["openapi"],
        "API paths": len(contract["paths"]),
        "API operations": len(operations),
        "Component schemas": len(schemas),
        "Top-level oneOf schemas": sum("oneOf" in schema for schema in schemas.values()),
        "Top-level allOf schemas": sum("allOf" in schema for schema in schemas.values()),
        "Documented If-Match parameters": sum(if_match(op) for op in operations.values()),
        "Russian translation leaves": leaf_count(json.loads(files[LOCALE])),
    }


def feature_counts(data):
    return collections.Counter(
        path.split("/")[4]
        for path in data[1]
        if path.startswith(SRC + "features/") and kind(path) in {"source", "test"}
    )


def changes(previous, current):
    for key in sorted(previous.keys() | current.keys()):
        if key not in previous:
            yield "added", key
        elif key not in current:
            yield "removed", key
        elif previous[key] != current[key]:
            yield "changed", key


def format_operation(key, operation):
    path, method = key
    return f"{method.upper()}\t{path}\t{operation['operationId']}\t{bool(if_match(operation))}"


def render(previous, current):
    before_commit, before_files, before_contract, before_ops = previous
    commit, files, contract, operations = current
    print("# React migration reference inventory\n")
    print(f"Initial plan revision: `{before_commit}`\n")
    print(f"Reference revision: `{commit}`\n")
    print("The inventory reads committed objects only. File classifications cover the\n"
          "entire React application, including declaration/build files and browser\n"
          "journeys. The headline counts use the initial plan's definitions: source\n"
          "TS/TSX/CSS excluding declarations/tests, text occurrences of `useQuery` and\n"
          "`useMutation` in those sources, and translation arrays counted as one dictionary\n"
          "leaf.\n")
    print("Regenerate from the repository root:\n")
    print("```sh")
    print(f"python3 docs/migration/frontend_inventory.py --previous {before_commit} --revision {commit} > docs/migration/react-inventory.md")
    print("```\n")
    print("## Reconciled counts\n\n```text\nMetric\tInitial\tReference")
    previous_metrics, current_metrics = metrics(previous), metrics(current)
    for name in previous_metrics:
        print(f"{name}\t{previous_metrics[name]}\t{current_metrics[name]}")
    print("```\n")
    print("## Feature folders (source and test files)\n\n```text\nFolder\tInitial\tReference")
    before_features, features = feature_counts(previous), feature_counts(current)
    for feature in sorted(before_features.keys() | features.keys()):
        print(f"{feature}\t{before_features[feature]}\t{features[feature]}")
    print("```\n")
    print("## Reference changes since the initial plan\n\n```text\nChange\tFile")
    for state, path in changes(before_files, files):
        print(f"{state}\t{path}")
    print("```\n\n```text\nChange\tMethod\tPath\tOperation ID\tIf-Match")
    for state, key in changes(before_ops, operations):
        print(f"{state}\t{format_operation(key, operations.get(key, before_ops.get(key)))}")
    print("```\n\n```text\nChange\tComponent schema")
    for state, name in changes(before_contract["components"]["schemas"], contract["components"]["schemas"]):
        print(f"{state}\t{name}")
    print("```\n")
    print("## Complete file inventory\n\n```text\nKind\tLines\tPath")
    for path in sorted(path for path in files if path.startswith(WEB)):
        try:
            lines = len(files[path].decode("utf-8").splitlines())
        except UnicodeDecodeError:
            lines = "-"
        print(f"{kind(path)}\t{lines}\t{path}")
    print("```\n")
    print("## Complete API operation inventory\n")
    print("Every operation ID is unique and matches the generated TypeScript client.\n")
    print("```text\nMethod\tPath\tOperation ID\tIf-Match")
    for key, operation in sorted(operations.items()):
        print(format_operation(key, operation))
    print("```")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--previous", required=True, help="Initial plan revision")
    parser.add_argument("--revision", required=True, help="Reference revision")
    args = parser.parse_args()
    render(snapshot(args.previous), snapshot(args.revision))


if __name__ == "__main__":
    main()
