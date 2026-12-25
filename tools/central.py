"""Publishes the JARs to Maven Central: https://central.sonatype.org/publish/publish-portal-api/. For release.yml.

central.py upload FOLDER VERSION   signs the JARs of the folder, uploads them and waits until Maven Central has checked them. Nothing is public yet.
                                   Prints the ID of the upload, or nothing if this version is already public
central.py publish ID              makes them public. This cannot be undone
central.py drop ID                 throws an upload away that is not public yet

Environment: CENTRAL_USERNAME and CENTRAL_PASSWORD, the two parts of a user token; for the upload GPG_PRIVATE_KEY and GPG_PASSPHRASE."""
import base64
import hashlib
import io
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid
import zipfile

ARTIFACTS = ("blendshape-router", "blendshape-router-vrcft", "blendshape-router-general")
GROUP = "io/github/jeka8833"
PORTAL = os.environ.get("CENTRAL_URL", "https://central.sonatype.com") + "/api/v1/publisher"
PUBLIC = os.environ.get("CENTRAL_PUBLIC_URL", "https://repo1.maven.org/maven2")
PAUSE = float(os.environ.get("CENTRAL_PAUSE", 10))  # seconds between two questions


def log(text):
    print(text, file=sys.stderr, flush=True)


def call(method, path, body=None, kind=None):
    token = base64.b64encode(f"{os.environ['CENTRAL_USERNAME']}:{os.environ['CENTRAL_PASSWORD']}".encode()).decode()
    request = urllib.request.Request(f"{PORTAL}/{path}", body, {"Authorization": f"Bearer {token}"}, method=method)
    if kind:
        request.add_header("Content-Type", kind)
    try:
        with urllib.request.urlopen(request, timeout=300) as answer:
            return answer.read().decode("utf-8")
    except urllib.error.HTTPError as error:
        if error.code >= 500 and path.startswith("status"):
            raise  # `wait` asks again
        sys.exit(f"Maven Central: {method} {path.split('?')[0]}: {error.code} {error.read().decode('utf-8', 'replace')[:1000]}")


def wait(upload, wanted, seconds):
    """The state, one of `wanted`, or the last one if it takes too long."""
    end, state = time.monotonic() + seconds, None
    while time.monotonic() < end:
        try:
            answer = json.loads(call("POST", f"status?id={urllib.parse.quote(upload)}"))
        except (urllib.error.URLError, TimeoutError) as error:  # a problem of the network, not an answer
            log(f"No answer, once more: {error}")
        else:
            if answer["deploymentState"] != state:
                state = answer["deploymentState"]
                log(f"Maven Central: {state}")
            if state == "FAILED":
                sys.exit(f"Maven Central refuses the files:\n{json.dumps(answer.get('errors'), indent=2)}")
            if state in wanted:
                break
        time.sleep(PAUSE)
    return state


def is_public(artifact, version):
    request = urllib.request.Request(f"{PUBLIC}/{GROUP}/{artifact}/{version}/{artifact}-{version}.pom", method="HEAD")
    try:
        with urllib.request.urlopen(request, timeout=60):
            return True
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return False
        raise


def files(folder, version):
    """Name in the repository and content. The POM is inside of the JAR."""
    for artifact in ARTIFACTS:
        name = f"{artifact}-{version}"
        with zipfile.ZipFile(folder / f"{name}.jar") as jar:
            yield f"{GROUP}/{artifact}/{version}/{name}.pom", jar.read(f"META-INF/maven/{GROUP.replace('/', '.')}/{artifact}/pom.xml")
        for ending in (".jar", "-sources.jar", "-javadoc.jar"):
            yield f"{GROUP}/{artifact}/{version}/{name}{ending}", (folder / f"{name}{ending}").read_bytes()


def bundle(folder, version):
    """Every file with a signature and with its checksums."""
    result = io.BytesIO()
    with tempfile.TemporaryDirectory() as home, zipfile.ZipFile(result, "w", zipfile.ZIP_DEFLATED) as archive:
        os.chmod(home, 0o700)

        def gpg(*arguments, data):
            # The passphrase goes through the input, so that no other program sees it.
            call_ = ["gpg", "--homedir", home, "--batch", "--yes", "--pinentry-mode", "loopback", "--passphrase-fd", "0", *arguments]
            done = subprocess.run(call_, input=os.environ["GPG_PASSPHRASE"].encode() + b"\n" + data, capture_output=True)
            if done.returncode:
                sys.exit(f"gpg: {done.stderr.decode('utf-8', 'replace')}")
            return done.stdout

        gpg("--import", data=os.environ["GPG_PRIVATE_KEY"].replace("\r\n", "\n").encode())
        for name, content in files(folder, version):
            archive.writestr(name, content)
            archive.writestr(f"{name}.asc", gpg("--armor", "--detach-sign", data=content))
            for kind in ("md5", "sha1"):
                archive.writestr(f"{name}.{kind}", hashlib.new(kind, content).hexdigest())
        subprocess.run(["gpgconf", "--homedir", home, "--kill", "all"], capture_output=True)  # it would keep the folder open
    return result.getvalue()


def upload(folder, version):
    public = [a for a in ARTIFACTS if is_public(a, version)]
    if len(public) == len(ARTIFACTS):
        return log(f"{version} is already public in Maven Central")
    if public:
        sys.exit(f"Only a part of {version} is public: {', '.join(public)}. Look at https://central.sonatype.com/publishing/deployments")
    border = uuid.uuid4().hex
    head = f'--{border}\r\nContent-Disposition: form-data; name="bundle"; filename="bundle.zip"\r\nContent-Type: application/octet-stream\r\n\r\n'
    body = head.encode() + bundle(pathlib.Path(folder), version) + f"\r\n--{border}--\r\n".encode()
    log(f"Uploading {len(body) // 1024} KB")
    name = urllib.parse.quote(f"BlendshapeRouter {version}")
    number = call("POST", f"upload?name={name}&publishingType=USER_MANAGED", body, f"multipart/form-data; boundary={border}").strip()
    print(number, flush=True)  # also if the check fails, for `drop`
    if wait(number, {"VALIDATED"}, 900) != "VALIDATED":
        sys.exit("Maven Central has not finished the check. Look at https://central.sonatype.com/publishing/deployments")


def publish(number):
    call("POST", f"deployment/{number}")
    if wait(number, {"PUBLISHED"}, 600) != "PUBLISHED":
        print("::warning::Maven Central still publishes, this can take half an hour. See https://central.sonatype.com/publishing/deployments")


def drop(number):
    if wait(number, {"PENDING", "VALIDATING", "VALIDATED", "PUBLISHING", "PUBLISHED"}, 60) == "VALIDATED":
        call("DELETE", f"deployment/{number}")
        log("The upload was thrown away")


if __name__ == "__main__":
    command, *arguments = sys.argv[1:]
    {"upload": upload, "publish": publish, "drop": drop}[command](*arguments)
