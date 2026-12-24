"""Compares the public C#, Java and Python API with the lists in tests/api. Run tools/run_examples.sh full first: it writes the new lists.

api_check.py            fails if something has disappeared or changed, or if something new is not in the lists yet
api_check.py --update   adds what is new. It refuses to remove something
api_check.py --update --breaking   also removes. Only before 1.0 or for a new major version"""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main():
    update, breaking, failed = "--update" in sys.argv, "--breaking" in sys.argv, False
    for language in ("csharp", "java", "python"):
        file = ROOT / f"tests/api/{language}.txt"
        new = set((ROOT / f"target/examples/api-{language}.txt").read_text("utf-8").splitlines())
        old = set(file.read_text("utf-8").splitlines()) if file.exists() else set()
        assert len(new) > 500, f"{language}: only {len(new)} lines"
        gone, more = sorted(old - new), sorted(new - old)
        for line in gone:
            print(f"{language}: GONE    {line}")
        for line in more[:20] if old else []:
            print(f"{language}: new     {line}")
        if (gone and not breaking) or ((gone or more) and not update):
            failed = True
            continue
        if gone or more:
            file.write_text("\n".join(sorted(new)) + "\n", "utf-8", newline="\n")
        print(f"{language}: {len(new)} public things, {len(more)} new, {len(gone)} gone")
    if failed:
        sys.exit("The public API has changed. New things: api_check.py --update. Gone or changed things break the programs of the users.")


main()
