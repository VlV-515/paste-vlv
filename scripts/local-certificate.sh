#!/usr/bin/env bash
# Creates a certificate to sign the app on this Mac, so that macOS keeps its permissions
# between versions. It stays in the login keychain, only codesign may use it without asking,
# and nothing on the Mac trusts it for anything else.
set -euo pipefail

NAME="Paste vlv local"
KEYCHAIN="$(security login-keychain | tr -d ' "')"

if security find-certificate -c "$NAME" "$KEYCHAIN" >/dev/null 2>&1; then
  echo "\"$NAME\" is already in the keychain."
  exit 0
fi

umask 077
FOLDER="$(mktemp -d)"
trap 'rm -f "$FOLDER"/{config,key.pem,cert.pem,both.p12}; rmdir "$FOLDER"' EXIT

cat > "$FOLDER/config" <<CONFIG
[req]
distinguished_name = name
x509_extensions = usage
prompt = no
[name]
CN = $NAME
[usage]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
CONFIG

/usr/bin/openssl req -x509 -newkey rsa:2048 -sha256 -nodes -days 3650 \
  -config "$FOLDER/config" -keyout "$FOLDER/key.pem" -out "$FOLDER/cert.pem" 2>/dev/null
# Only for the way into the keychain.
PASSWORD="$(/usr/bin/openssl rand -hex 24)"
export PASSWORD
/usr/bin/openssl pkcs12 -export -name "$NAME" -inkey "$FOLDER/key.pem" -in "$FOLDER/cert.pem" \
  -out "$FOLDER/both.p12" -passout env:PASSWORD
# -x: the key cannot be exported from the keychain.
security import "$FOLDER/both.p12" -k "$KEYCHAIN" -f pkcs12 -P "$PASSWORD" -x -T /usr/bin/codesign >/dev/null
echo "Created \"$NAME\". The first time it signs, macOS asks for your password: choose Always Allow."
