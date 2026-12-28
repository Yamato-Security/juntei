#!/usr/bin/env python3
# Copyright (C) 2026 Shirofune Security Co., Ltd.
#
# Unless explicitly acquired and licensed from Licensor under another license, the contents of this
# file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
# allowed by the RPL, and You may not copy or use this file in either source code or executable
# form, except in compliance with the terms and conditions of the RPL.
#
# All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
# OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
# INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
# PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
# and limitations under the RPL.

"""Write the synthetic DPAPI fixtures of parse-dpapi: made-up accounts, passwords, master keys,
CREDHIST, credentials, a vault, machine keys, SYSTEM and SECURITY hives holding a made-up
DPAPI_SYSTEM, Wi-Fi profiles, Chromium Local State files, a domain backup key (.pvk), damaged
copies and a second computer whose profile has the same name. Every value comes from a seeded random generator, so the output is the same on every run
(with the pycryptodome version the README names).

Usage: python3 make_synthetic.py <OUTPUT_DIR>
"""

import base64
import hashlib
import hmac
import json
import os
import random
import struct
import sys
import uuid

from Crypto.Cipher import AES, DES3, ChaCha20_Poly1305, PKCS1_v1_5
from Crypto.Hash import MD4
from Crypto.PublicKey import RSA

RNG = random.Random(216_2026)


def rnd(n):
    return bytes(RNG.getrandbits(8) for _ in range(n))


# --- made-up accounts and keys ------------------------------------------------------------------

MACHINE_SID = "S-1-5-21-1000000001-2000000002-3000000003"
SAMPLE_SID = MACHINE_SID + "-1001"
DOMAIN_SID = "S-1-5-21-3000000004-2000000005-1000000006-1105"
LEGACY_SID = "S-1-5-21-3000000004-2000000005-1000000006-1106"
PASSWORD_OLDEST = "Sample-Pass-2024!"
PASSWORD_OLD = "Sample-Pass-2025!"
PASSWORD = "Sample-Pass-2026!"
DOMAIN_PASSWORD = "Domain-Pass-2026!"
LEGACY_PASSWORD = "Legacy-Pass-2026!"
# a second computer with its own "sample" profile
SAMPLE_B_SID = "S-1-5-21-1000000011-2000000012-3000000013-1001"
PASSWORD_B_OLD = "Vista-Pass-2008!"
PASSWORD_B = "Sample-B-Pass-2026!"

CALG_3DES = 0x6603
CALG_AES_256 = 0x6610
CALG_SHA1 = 0x8004
CALG_HMAC = 0x8009
CALG_SHA_512 = 0x800E
PROVIDER = uuid.UUID("df9d8cd0-1501-11d1-8c7a-00c04fc297eb").bytes_le
FILETIME_2026 = 134_100_000_000_000_000  # 2025-12-12 08:00 UTC

HASHES = {CALG_SHA1: hashlib.sha1, CALG_HMAC: hashlib.sha1, CALG_SHA_512: hashlib.sha512}
CIPHERS = {CALG_3DES: (24, 8), CALG_AES_256: (32, 16)}


def utf16(text):
    return text.encode("utf-16le")


def lp(data):
    return struct.pack("<I", len(data)) + data


def guid_le(text):
    return uuid.UUID(text).bytes_le


def new_guid():
    return str(uuid.UUID(bytes=rnd(16), version=4))


def sid_bytes(sid):
    parts = sid.split("-")
    authority = int(parts[2])
    subs = [int(p) for p in parts[3:]]
    return (
        bytes([1, len(subs)])
        + authority.to_bytes(6, "big")
        + b"".join(struct.pack("<I", s) for s in subs)
    )


def nt_hash(password):
    return MD4.new(utf16(password)).digest()


def sha1(data):
    return hashlib.sha1(data).digest()


def user_key(password_hash, sid):
    return hmac.new(password_hash, utf16(sid + "\0"), hashlib.sha1).digest()


def protected_user_key(nt, sid):
    first = hashlib.pbkdf2_hmac("sha256", nt, utf16(sid), 10000)
    second = hashlib.pbkdf2_hmac("sha256", first, utf16(sid), 1)[:16]
    return user_key(second, sid)


def cipher(alg, key, iv):
    if alg == CALG_3DES:
        return DES3.new(key, DES3.MODE_CBC, iv=iv)
    return AES.new(key, AES.MODE_CBC, iv=iv)


def pbkdf2_ms(hash_fn, password, salt, rounds, length):
    """DPAPI's PBKDF2: each round's HMAC is taken over the running XOR."""
    out = b""
    block = 1
    while len(out) < length:
        acc = hmac.new(password, salt + struct.pack(">I", block), hash_fn).digest()
        for _ in range(rounds - 1):
            actual = hmac.new(password, acc, hash_fn).digest()
            acc = bytes(a ^ b for a, b in zip(acc, actual))
        out += acc
        block += 1
    return out[:length]


def pkcs7(data, block):
    n = block - len(data) % block
    return data + bytes([n]) * n


# --- master keys --------------------------------------------------------------------------------


def key_section(prekey, master_key, hash_alg=CALG_SHA_512, cipher_alg=CALG_AES_256, rounds=4000):
    hash_fn = HASHES[hash_alg]
    key_len, block = CIPHERS[cipher_alg]
    salt = rnd(16)
    hmac_salt = rnd(16)
    mac = hmac.new(hmac.new(prekey, hmac_salt, hash_fn).digest(), master_key, hash_fn).digest()
    # The key is the last 64 bytes: padding goes between the HMAC and the key.
    gap = (-(16 + len(mac) + 64)) % block
    clear = hmac_salt + mac + b"\0" * gap + master_key
    derived = pbkdf2_ms(hash_fn, prekey, salt, rounds, key_len + block)
    data = cipher(cipher_alg, derived[:key_len], derived[key_len:]).encrypt(clear)
    return struct.pack("<I", 2) + salt + struct.pack("<III", rounds, hash_alg, cipher_alg) + data


def domain_section(rsa_key, backup_guid, master_key):
    plain = struct.pack("<II", 64, 32) + master_key + rnd(32)
    secret = PKCS1_v1_5.new(rsa_key.publickey(), randfunc=rnd).encrypt(plain)
    access_check = rnd(88)
    return (
        struct.pack("<III", 2, len(secret), len(access_check))
        + guid_le(backup_guid)
        + secret[::-1]
        + access_check
    )


def master_key_file(guid, flags, master, backup=b"", credhist_guid=None, domain=b""):
    credhist = struct.pack("<I", 3) + guid_le(credhist_guid) if credhist_guid else b""
    header = (
        struct.pack("<III", 2, 0, 0)
        + utf16(guid).ljust(72, b"\0")
        + struct.pack("<III", 0, 0, flags)
        + struct.pack("<QQQQ", len(master), len(backup), len(credhist), len(domain))
    )
    return header + master + backup + credhist + domain


def filler_section():
    """A backup key section: its content is not used here."""
    return struct.pack("<I", 2) + rnd(16) + struct.pack("<III", 4000, CALG_SHA_512, CALG_AES_256) + rnd(112)


def preferred(guid, expiry):
    return guid_le(guid) + struct.pack("<Q", expiry)


# --- CREDHIST -----------------------------------------------------------------------------------


def credhist_entry(newer_prekey, sid, sha, nt, guid, rounds=4000):
    salt = rnd(16)
    clear = sha + nt + b"\0" * 12
    derived = pbkdf2_ms(hashlib.sha512, newer_prekey, salt, rounds, 48)
    data = AES.new(derived[:32], AES.MODE_CBC, iv=derived[32:]).encrypt(clear)
    sid_raw = sid_bytes(sid)
    entry = (
        struct.pack("<IIII", 1, CALG_SHA_512, rounds, len(sid_raw))
        + struct.pack("<III", CALG_AES_256, 20, 20)
        + salt
        + sid_raw
        + data
        + struct.pack("<I", 1)
        + guid_le(guid)
    )
    return entry + struct.pack("<I", len(entry) + 4)


def credhist_entry_alg(newer_prekey, sid, sha, nt, guid, hash_alg, cipher_alg, rounds=4000):
    """An entry with other algorithms: the hashes are padded to the cipher's block, 8 bytes for
    3DES as Windows Vista writes them."""
    hash_fn = HASHES[hash_alg]
    key_len, block = CIPHERS[cipher_alg]
    salt = rnd(16)
    clear = sha + nt + b"\0" * 4
    clear += b"\0" * ((-len(clear)) % block)
    derived = pbkdf2_ms(hash_fn, newer_prekey, salt, rounds, key_len + block)
    data = cipher(cipher_alg, derived[:key_len], derived[key_len:]).encrypt(clear)
    sid_raw = sid_bytes(sid)
    entry = (
        struct.pack("<IIII", 1, hash_alg, rounds, len(sid_raw))
        + struct.pack("<III", cipher_alg, 20, 20)
        + salt
        + sid_raw
        + data
        + struct.pack("<I", 1)
        + guid_le(guid)
    )
    return entry + struct.pack("<I", len(entry) + 4)


def credhist_file(current_guid, entries_oldest_first):
    return struct.pack("<I", 1) + guid_le(current_guid) + struct.pack("<I", 0) + b"".join(entries_oldest_first)


# --- blobs --------------------------------------------------------------------------------------


def derive_session(hash_fn, block_len, session, key_len):
    if len(session) >= key_len:
        return session
    padded = session.ljust(block_len, b"\0")
    ipad = bytes(b ^ 0x36 for b in padded)
    opad = bytes(b ^ 0x5C for b in padded)
    return hash_fn(ipad).digest() + hash_fn(opad).digest()


def blob(master_key, master_key_guid, plain, description="", cipher_alg=CALG_AES_256,
         hash_alg=CALG_SHA_512, flags=0):
    hash_fn = HASHES[hash_alg]
    key_len, block = CIPHERS[cipher_alg]
    hash_len = hash_fn().digest_size
    block_len = hash_fn().block_size
    key_hash = sha1(master_key)
    salt = rnd(32)
    hmac2 = rnd(32)
    session = hmac.new(key_hash, salt, hash_fn).digest()
    key = derive_session(hash_fn, block_len, session, key_len)[:key_len]
    data = cipher(cipher_alg, key, b"\0" * block).encrypt(pkcs7(plain, block))
    desc = utf16(description + "\0") if description else b""
    body = (
        struct.pack("<I", 1)
        + guid_le(master_key_guid)
        + struct.pack("<I", flags)
        + lp(desc)
        + struct.pack("<II", cipher_alg, key_len * 8)
        + lp(salt)
        + lp(b"")
        + struct.pack("<II", hash_alg, hash_len * 8)
        + lp(hmac2)
        + lp(data)
    )
    sign = hmac.new(key_hash, hmac2 + body, hash_fn).digest()
    return struct.pack("<I", 1) + PROVIDER + body + lp(sign)


# --- Credential Manager -------------------------------------------------------------------------


def credential_plain(kind, persist, written, target, user, secret, comment="", alias="",
                     attributes=()):
    def text(value):
        return utf16(value + "\0") if value else b""

    body = lp(text(target)) + lp(text(alias)) + lp(text(comment)) + lp(b"") + lp(text(user)) + lp(secret)
    for keyword, value in attributes:
        body += struct.pack("<I", 0) + lp(utf16(keyword + "\0")) + lp(value)
    head_len = 48
    return (
        struct.pack("<IIIII", 0x30, head_len + len(body), 0, kind, 0)
        + struct.pack("<Q", written)
        + struct.pack("<IIIQ", len(secret), persist, len(attributes), 0)
        + body
    )


def credential_file(data):
    return struct.pack("<III", 1, len(data), 0) + data


# --- vaults -------------------------------------------------------------------------------------


def vault_policy(vault_guid, name, key_blob):
    desc = utf16(name + "\0")
    inner = rnd(16)
    return (
        struct.pack("<I", 1)
        + guid_le(vault_guid)
        + lp(desc)
        + struct.pack("<III", 1, 0, 1)
        + struct.pack("<I", 36 + len(key_blob))
        + inner
        + inner
        + lp(key_blob)
    )


def vault_keys(key1, key2):
    def wrap(key, unknown):
        inner = struct.pack("<II", 1, unknown) + b"KDBM" + struct.pack("<II", 1, len(key)) + key
        return lp(inner)

    return wrap(key1, 2) + wrap(key2, 1)


def vault_schema(schema_guid, name):
    return struct.pack("<I", 1) + guid_le(schema_guid) + struct.pack("<II", 0, 10) + lp(utf16(name + "\0"))


def vault_credential(schema_guid, written, key1, key2, resource, identity, secret,
                     friendly="", secret_id=3):
    """Attributes 1 and 2 hold lookup hashes (AES-128, no IV); the last attribute holds the
    elements (AES-256 with an IV)."""

    def plain_attribute(attr_id, value):
        data = AES.new(key1, AES.MODE_CBC, iv=b"\0" * 16).encrypt(pkcs7(sha1(value), 16))
        return struct.pack("<IIII", attr_id, 2, 7, 10) + struct.pack("<I", len(data) + 1) + b"\0" + data

    elements = struct.pack("<III", 1, 3, 1)
    for element_id, value in [(2, utf16(identity + "\0")), (1, utf16(resource + "\0")), (3, secret)]:
        elements += struct.pack("<I", element_id) + lp(value)
    iv = rnd(16)
    data = AES.new(key2, AES.MODE_CBC, iv=iv).encrypt(pkcs7(elements, 16))
    head = struct.pack("<IIII", secret_id, 0, 7, 10) + b"\0" * 6
    if secret_id >= 100:
        head += struct.pack("<I", 0)
    secret_attribute = head + struct.pack("<I", len(data) + 16 + 5) + b"\1" + lp(iv) + data
    attributes = [
        (1, plain_attribute(1, utf16(resource))),
        (2, plain_attribute(2, utf16(identity))),
        (secret_id, secret_attribute),
    ]
    name = utf16(friendly + "\0") if friendly else b""
    fixed = guid_le(schema_guid) + struct.pack("<IQII", 3, written, 0xFFFFFFFF, 0) + lp(name)
    map_size = 12 * len(attributes)
    offset = len(fixed) + 4 + map_size
    entries = b""
    body = b""
    for attr_id, raw in attributes:
        entries += struct.pack("<III", attr_id, offset + len(body), 0)
        body += raw
    return fixed + struct.pack("<I", map_size) + entries + body


# --- PVK ----------------------------------------------------------------------------------------


def pvk(rsa_key):
    bits = rsa_key.size_in_bits()

    def le(n, size):
        return int(n).to_bytes(size, "little")

    blob_data = (
        struct.pack("<BBHI", 7, 2, 0, 0xA400)
        + b"RSA2"
        + struct.pack("<II", bits, rsa_key.e)
        + le(rsa_key.n, bits // 8)
        + le(rsa_key.p, bits // 16)
        + le(rsa_key.q, bits // 16)
        + le(rsa_key.d % (rsa_key.p - 1), bits // 16)
        + le(rsa_key.d % (rsa_key.q - 1), bits // 16)
        + le(pow(rsa_key.q, -1, rsa_key.p), bits // 16)
        + le(rsa_key.d, bits // 8)
    )
    return struct.pack("<IIIIII", 0xB0B5F11E, 0, 1, 0, 0, len(blob_data)) + blob_data


# --- registry hives -----------------------------------------------------------------------------


class Node:
    def __init__(self):
        self.children = {}
        self.values = {}
        self.cls = None

    def key(self, path):
        node = self
        for part in path.split("\\"):
            node = node.children.setdefault(part, Node())
        return node


def name_hash(name):
    value = 0
    for ch in name.upper():
        value = (value * 37 + ord(ch)) & 0xFFFFFFFF
    return value


def hive(root, name):
    """A small, clean hive: one hbin, lh subkey lists, class names where set."""
    data = bytearray(32)

    def cell(raw):
        offset = len(data)
        size = (len(raw) + 4 + 7) // 8 * 8
        data.extend(struct.pack("<i", -size) + raw + b"\0" * (size - 4 - len(raw)))
        return offset

    def key(key_name, node, is_root):
        ordered = sorted(node.children.items(), key=lambda kv: kv[0].upper())
        children = [(key(n, c, False), name_hash(n)) for n, c in ordered]
        values = []
        for value_name, (kind, raw) in node.values.items():
            if len(raw) <= 4:
                length = 0x80000000 | len(raw)
                pointer = int.from_bytes(raw.ljust(4, b"\0"), "little")
            else:
                length = len(raw)
                pointer = cell(raw)
            encoded = value_name.encode("ascii")
            # flag 1: the name is ASCII; the default value has no name and no flag
            vk = b"vk" + struct.pack("<HIIIHH", len(encoded), length, pointer, kind, 1 if encoded else 0, 0) + encoded
            values.append(cell(vk))
        subkeys = (
            cell(b"lh" + struct.pack("<H", len(children)) + b"".join(struct.pack("<II", c, h) for c, h in children))
            if children
            else 0xFFFFFFFF
        )
        value_list = cell(b"".join(struct.pack("<I", v) for v in values)) if values else 0xFFFFFFFF
        class_offset, class_len = 0xFFFFFFFF, 0
        if node.cls is not None:
            raw = utf16(node.cls)
            class_offset, class_len = cell(raw), len(raw)
        nk = bytearray(0x4C)
        nk[0:2] = b"nk"
        struct.pack_into("<H", nk, 2, 0x2C if is_root else 0x20)
        struct.pack_into("<Q", nk, 4, FILETIME_2026)
        for at, value in [
            (0x10, 0xFFFFFFFF),
            (0x14, len(children)),
            (0x1C, subkeys),
            (0x20, 0xFFFFFFFF),
            (0x24, len(values)),
            (0x28, value_list),
            (0x2C, 0xFFFFFFFF),
            (0x30, class_offset),
        ]:
            struct.pack_into("<I", nk, at, value)
        struct.pack_into("<HH", nk, 0x48, len(key_name), class_len)
        return cell(bytes(nk) + key_name.encode("ascii"))

    root_offset = key("ROOT", root, True)
    size = (len(data) + 8 + 4095) // 4096 * 4096
    data.extend(struct.pack("<i", size - len(data)))
    data.extend(b"\0" * (size - len(data)))
    data[0:4] = b"hbin"
    struct.pack_into("<I", data, 8, size)
    base = bytearray(4096)
    base[0:4] = b"regf"
    for at, value in [(4, 1), (8, 1), (20, 1), (24, 5), (32, 1), (36, root_offset), (40, size)]:
        struct.pack_into("<I", base, at, value)
    encoded = utf16(name)[:64]
    base[0x30 : 0x30 + len(encoded)] = encoded
    checksum = 0
    for i in range(0, 508, 4):
        checksum ^= struct.unpack_from("<I", base, i)[0]
    struct.pack_into("<I", base, 508, checksum)
    return bytes(base) + bytes(data)


BOOT_KEY_ORDER = [8, 5, 4, 2, 11, 9, 13, 3, 0, 6, 1, 12, 14, 10, 15, 7]


def lsa_encrypt(key, secret):
    """An LSA_SECRET value (Windows Vista and later)."""
    salt = rnd(32)
    plain = struct.pack("<I", len(secret)) + b"\0" * 12 + secret
    plain += b"\0" * ((-len(plain)) % 16)
    sha = hashlib.sha256(key)
    for _ in range(1000):
        sha.update(salt)
    aes = AES.new(sha.digest(), AES.MODE_ECB)
    return struct.pack("<I", 1) + rnd(16) + struct.pack("<II", 1, 0) + salt + aes.encrypt(plain)


def system_and_security(boot_key, lsa_key, dpapi_current, dpapi_old):
    scrambled = bytearray(16)
    for i, at in enumerate(BOOT_KEY_ORDER):
        scrambled[at] = boot_key[i]
    system = Node()
    system.key("Select").values["Current"] = (4, struct.pack("<I", 1))
    lsa = "ControlSet001\\Control\\Lsa"
    for i, name in enumerate(["JD", "Skew1", "GBG", "Data"]):
        system.key(f"{lsa}\\{name}").cls = scrambled[i * 4 : i * 4 + 4].hex()
    system.key("ControlSet001\\Control\\ComputerName\\ComputerName").values["ComputerName"] = (
        1,
        utf16("HOST01\0"),
    )
    security = Node()
    security.key("Policy\\PolEKList").values[""] = (0, lsa_encrypt(boot_key, rnd(52) + lsa_key + rnd(12)))
    secrets = "Policy\\Secrets\\DPAPI_SYSTEM"
    security.key(f"{secrets}\\CurrVal").values[""] = (0, lsa_encrypt(lsa_key, dpapi_current))
    security.key(f"{secrets}\\OldVal").values[""] = (0, lsa_encrypt(lsa_key, dpapi_old))
    return hive(system, "SYSTEM"), hive(security, "SECURITY")


# --- Wi-Fi and Local State ----------------------------------------------------------------------


def wifi_profile(name, authentication, encryption, key_type=None, protected=True, key_material=None):
    shared = ""
    if key_material is not None:
        shared = (
            "\t\t\t<sharedKey>\n"
            f"\t\t\t\t<keyType>{key_type}</keyType>\n"
            f"\t\t\t\t<protected>{'true' if protected else 'false'}</protected>\n"
            f"\t\t\t\t<keyMaterial>{key_material}</keyMaterial>\n"
            "\t\t\t</sharedKey>\n"
        )
    one_x = "true" if authentication.endswith("WPA2") or authentication == "WPA3ENT192" else "false"
    return (
        '<?xml version="1.0"?>\n'
        '<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">\n'
        f"\t<name>{name}</name>\n"
        "\t<SSIDConfig>\n\t\t<SSID>\n"
        f"\t\t\t<hex>{name.encode().hex().upper()}</hex>\n"
        f"\t\t\t<name>{name}</name>\n"
        "\t\t</SSID>\n\t</SSIDConfig>\n"
        "\t<connectionType>ESS</connectionType>\n\t<connectionMode>auto</connectionMode>\n"
        "\t<MSM>\n\t\t<security>\n\t\t\t<authEncryption>\n"
        f"\t\t\t\t<authentication>{authentication}</authentication>\n"
        f"\t\t\t\t<encryption>{encryption}</encryption>\n"
        f"\t\t\t\t<useOneX>{one_x}</useOneX>\n"
        "\t\t\t</authEncryption>\n"
        f"{shared}"
        "\t\t</security>\n\t</MSM>\n"
        "</WLANProfile>\n"
    ).encode()


FLAG1_KEY = bytes.fromhex("B31C6E241AC846728DA9C1FAC4936651CFFB944D143AB816276BCC6DA0284787")
FLAG2_KEY = bytes.fromhex("E98F37D7F4E1FA433D19304DC2258042090E2D1D7EEA7670D41F738D08729660")


def app_bound_content(key, flag):
    if flag is None:
        return key
    iv = rnd(12)
    if flag == 1:
        sealed, tag = AES.new(FLAG1_KEY, AES.MODE_GCM, nonce=iv).encrypt_and_digest(key)
        return b"\1" + iv + sealed + tag
    if flag == 2:
        sealed, tag = ChaCha20_Poly1305.new(key=FLAG2_KEY, nonce=iv).encrypt_and_digest(key)
        return b"\2" + iv + sealed + tag
    # flag 3: a CNG-held key encrypts the AES key; Juntei can only report it
    return b"\3" + rnd(32) + iv + rnd(32) + rnd(16)


def local_state(encrypted_key=None, app_bound_key=None):
    os_crypt = {}
    if encrypted_key is not None:
        os_crypt["encrypted_key"] = base64.b64encode(b"DPAPI" + encrypted_key).decode()
    if app_bound_key is not None:
        os_crypt["app_bound_encrypted_key"] = base64.b64encode(b"APPB" + app_bound_key).decode()
    return json.dumps({"browser": {"enabled_labs_experiments": []}, "os_crypt": os_crypt}, indent=1).encode()


# --- the collection -----------------------------------------------------------------------------


def write(root, relative, data):
    path = os.path.join(root, *relative.split("/"))
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)


def main(out):
    files = {}
    secrets = {}

    def put(relative, data):
        files[relative] = data

    rsa_key = RSA.generate(2048, randfunc=rnd)
    backup_guid = new_guid()
    put("domain-backup-key.pvk", pvk(rsa_key))

    # SYSTEM and SECURITY hives with DPAPI_SYSTEM (current and old values)
    boot_key = rnd(16)
    lsa_key = rnd(32)
    dpapi_current = struct.pack("<I", 1) + rnd(40)
    dpapi_old = struct.pack("<I", 1) + rnd(40)
    machine_half, user_half = dpapi_current[4:24], dpapi_current[24:44]
    old_machine_half = dpapi_old[4:24]
    system, security = system_and_security(boot_key, lsa_key, dpapi_current, dpapi_old)
    c = "C/"
    put(c + "Windows/System32/config/SYSTEM", system)
    put(c + "Windows/System32/config/SECURITY", security)
    secrets["DPAPI_SYSTEM"] = dpapi_current[4:].hex()

    # machine master keys: two opened with the machine half (one with the old DPAPI_SYSTEM), one
    # with the user half (SYSTEM's own keys)
    protect = c + "Windows/System32/Microsoft/Protect/S-1-5-18/"
    machine_guid, old_machine_guid, system_user_guid = new_guid(), new_guid(), new_guid()
    machine_mk, old_machine_mk, system_user_mk = rnd(64), rnd(64), rnd(64)
    put(protect + machine_guid, master_key_file(machine_guid, 6, key_section(machine_half, machine_mk), filler_section(), "00000000-0000-0000-0000-000000000000"))
    put(protect + old_machine_guid, master_key_file(old_machine_guid, 6, key_section(old_machine_half, old_machine_mk), filler_section(), "00000000-0000-0000-0000-000000000000"))
    put(protect + "Preferred", preferred(machine_guid, FILETIME_2026 + 90 * 864_000_000_000))
    put(protect + "User/" + system_user_guid, master_key_file(system_user_guid, 6, key_section(user_half, system_user_mk), filler_section(), "00000000-0000-0000-0000-000000000000"))
    put(protect + "User/Preferred", preferred(system_user_guid, FILETIME_2026 + 90 * 864_000_000_000))

    # SYSTEM's credential (a scheduled task's stored password)
    put(
        c + "Windows/System32/config/systemprofile/AppData/Local/Microsoft/Credentials/" + rnd(16).hex().upper(),
        credential_file(blob(system_user_mk, system_user_guid, credential_plain(2, 2, FILETIME_2026 + 1, "Domain:batch=TaskScheduler:Task:{00000000-1111-2222-3333-444444444444}", "HOST01\\sample", utf16("Task-Secret-9")), "Local Credential Data\r\n", flags=0x20000000)),
    )

    # Wi-Fi: a WPA2 passphrase (machine key), an unprotected exported key, an enterprise profile
    wifi = c + "ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}/"
    wifi_blob = blob(machine_mk, machine_guid, b"Lab-Passphrase-7\0")
    put(wifi + "{0A000000-0000-4000-8000-000000000001}.xml", wifi_profile("Lab-WiFi", "WPA2PSK", "AES", "passPhrase", True, wifi_blob.hex().upper()))
    put(wifi + "{0A000000-0000-4000-8000-000000000002}.xml", wifi_profile("Guest-WiFi", "WPA2PSK", "AES", "passPhrase", False, "Guest-Passphrase-8"))
    put(wifi + "{0A000000-0000-4000-8000-000000000003}.xml", wifi_profile("Corp-WiFi", "WPA2", "AES"))

    # the local user "sample": three passwords over time, CREDHIST, master keys
    profile = c + "Users/sample/"
    user_protect = profile + "AppData/Roaming/Microsoft/Protect/"
    sha_oldest, nt_oldest = sha1(utf16(PASSWORD_OLDEST)), nt_hash(PASSWORD_OLDEST)
    sha_old, nt_old = sha1(utf16(PASSWORD_OLD)), nt_hash(PASSWORD_OLD)
    sha_now = sha1(utf16(PASSWORD))
    credhist_guids = [new_guid(), new_guid(), new_guid()]
    put(
        user_protect + "CREDHIST",
        credhist_file(
            credhist_guids[0],
            [
                credhist_entry(user_key(sha_old, SAMPLE_SID), SAMPLE_SID, sha_oldest, nt_oldest, credhist_guids[1]),
                credhist_entry(user_key(sha_now, SAMPLE_SID), SAMPLE_SID, sha_old, nt_old, credhist_guids[2]),
            ],
        ),
    )
    folder = user_protect + SAMPLE_SID + "/"
    current_guid, legacy_guid, oldest_guid = new_guid(), new_guid(), new_guid()
    current_mk, legacy_mk, oldest_mk = rnd(64), rnd(64), rnd(64)
    put(folder + current_guid, master_key_file(current_guid, 5, key_section(user_key(sha_now, SAMPLE_SID), current_mk), filler_section(), credhist_guids[2]))
    # a Windows Vista style key: 3DES and HMAC-SHA-1
    put(folder + legacy_guid, master_key_file(legacy_guid, 5, key_section(user_key(sha_now, SAMPLE_SID), legacy_mk, CALG_HMAC, CALG_3DES, 1000), filler_section(), credhist_guids[2]))
    # still encrypted with the oldest password: only CREDHIST opens it
    put(folder + oldest_guid, master_key_file(oldest_guid, 5, key_section(user_key(sha_oldest, SAMPLE_SID), oldest_mk), filler_section(), credhist_guids[0]))
    put(folder + "Preferred", preferred(current_guid, FILETIME_2026 + 90 * 864_000_000_000))
    secrets["sample master key " + current_guid] = current_mk.hex()

    def cred(relative, mk, mk_guid, plain, description):
        put(profile + relative + rnd(16).hex().upper(), credential_file(blob(mk, mk_guid, plain, description, flags=0x20000000)))

    roaming = "AppData/Roaming/Microsoft/Credentials/"
    local = "AppData/Local/Microsoft/Credentials/"
    cred(roaming, current_mk, current_guid, credential_plain(1, 3, FILETIME_2026 + 10, "LegacyGeneric:target=sample/generic", "sample-generic", utf16("Generic-Secret-1"), comment="Made-up generic credential"), "Enterprise Credential Data\r\n")
    cred(roaming, current_mk, current_guid, credential_plain(2, 3, FILETIME_2026 + 20, "Domain:target=fileserver.example.test", "EXAMPLE\\sample", utf16("Domain-Secret-2"), attributes=[("Sample:Attribute:A", b"\x01\x02"), ("Sample:Attribute:B", utf16("value"))]), "Enterprise Credential Data\r\n")
    cred(roaming, current_mk, current_guid, credential_plain(4, 3, FILETIME_2026 + 30, "Domain:target=TERMSRV/rdp.example.test", "EXAMPLE\\sample", utf16("Rdp-Secret-3"), alias="rdp"), "Enterprise Credential Data\r\n")
    cred(local, current_mk, current_guid, credential_plain(1, 2, FILETIME_2026 + 40, "LegacyGeneric:target=sample/binary", "sample-binary", bytes([0, 1, 2, 3, 0xFE, 0xFF, 0x10, 0x20])), "Local Credential Data\r\n")
    cred(local, current_mk, current_guid, credential_plain(1, 2, FILETIME_2026 + 50, "LegacyGeneric:target=sample/utf8", "sample-utf8", "Token-Secret-ü".encode()), "Local Credential Data\r\n")
    cred(local, legacy_mk, legacy_guid, credential_plain(1, 2, FILETIME_2026 + 60, "LegacyGeneric:target=sample/legacy", "sample-legacy", utf16("Legacy-Secret-4")), "Local Credential Data\r\n")
    cred(local, oldest_mk, oldest_guid, credential_plain(1, 2, FILETIME_2026 + 70, "LegacyGeneric:target=sample/oldest", "sample-oldest", utf16("Oldest-Secret-5")), "Local Credential Data\r\n")
    # a credential whose master key is not in the collection
    cred(local, rnd(64), "0badc0de-0000-4000-8000-000000000001", credential_plain(1, 2, FILETIME_2026 + 80, "LegacyGeneric:target=sample/missing", "sample-missing", utf16("Missing-Secret")), "Local Credential Data\r\n")

    # the vault, a known schema with its .vsch file and an unknown one without
    vault_guid = "4BF4C442-9B8A-41A0-B380-DD4A704DDB28"
    vault = profile + "AppData/Local/Microsoft/Vault/" + vault_guid + "/"
    key1, key2 = rnd(16), rnd(32)
    put(vault + "Policy.vpol", vault_policy(vault_guid, "Web Credentials", blob(current_mk, current_guid, vault_keys(key1, key2))))
    web_schema = "3CCD5499-87A8-4B10-A215-608888DD3B55"
    put(vault + web_schema + ".vsch", vault_schema(web_schema, "Windows Web Password Credential"))
    put(vault + rnd(20).hex().upper() + ".vcrd", vault_credential(web_schema, FILETIME_2026 + 100, key1, key2, "https://portal.example.test/", "sample@example.test", utf16("Vault-Secret-6\0")))
    put(vault + rnd(20).hex().upper() + ".vcrd", vault_credential("5A1E0000-0000-4000-8000-0000000000AA", FILETIME_2026 + 110, key1, key2, "app://sample.example.test", "sample", utf16("Vault-Secret-7\0"), friendly="Sample App", secret_id=100))

    # Chromium browsers: the DPAPI key and app-bound keys of each kind
    browser_key = bytes(range(0x40, 0x60))
    local_data = profile + "AppData/Local/"
    def app_bound(flag):
        content = app_bound_content(browser_key, flag)
        header = utf16("C:\\Program Files\\Example\\Application")
        clear = lp(header) + lp(content)
        user_layer = blob(current_mk, current_guid, clear)
        return blob(system_user_mk, system_user_guid, user_layer)

    put(local_data + "Google/Chrome/User Data/Local State", local_state(blob(current_mk, current_guid, browser_key, "Google Chrome"), app_bound(1)))
    put(local_data + "Microsoft/Edge/User Data/Local State", local_state(blob(current_mk, current_guid, browser_key, "Microsoft Edge"), app_bound(None)))
    put(local_data + "BraveSoftware/Brave-Browser/User Data/Local State", local_state(blob(current_mk, current_guid, browser_key), app_bound(2)))
    put(local_data + "Chromium/User Data/Local State", local_state(None, app_bound(3)))

    # a domain user: the master key opens with the NT hash (the newer PBKDF2 form) or the domain
    # backup key; a second user's key uses the older NT hash form
    domain_profile = c + "Users/domainuser/AppData/Roaming/Microsoft/Protect/" + DOMAIN_SID + "/"
    domain_guid = new_guid()
    domain_mk = rnd(64)
    put(domain_profile + domain_guid, master_key_file(domain_guid, 0, key_section(protected_user_key(nt_hash(DOMAIN_PASSWORD), DOMAIN_SID), domain_mk), filler_section(), new_guid(), domain_section(rsa_key, backup_guid, domain_mk)))
    put(domain_profile + "Preferred", preferred(domain_guid, FILETIME_2026 + 90 * 864_000_000_000))
    put(c + "Users/domainuser/AppData/Local/Microsoft/Credentials/" + rnd(16).hex().upper(), credential_file(blob(domain_mk, domain_guid, credential_plain(1, 2, FILETIME_2026 + 200, "LegacyGeneric:target=domain/generic", "EXAMPLE\\domainuser", utf16("Domain-User-Secret")), "Local Credential Data\r\n", flags=0x20000000)))
    legacy_profile = c + "Users/legacyuser/AppData/Roaming/Microsoft/Protect/" + LEGACY_SID + "/"
    legacy_domain_guid = new_guid()
    put(legacy_profile + legacy_domain_guid, master_key_file(legacy_domain_guid, 0, key_section(user_key(nt_hash(LEGACY_PASSWORD), LEGACY_SID), rnd(64)), filler_section(), new_guid(), domain_section(rsa_key, backup_guid, rnd(64))))

    # --- damaged copies, each in its own place ------------------------------------------------
    d = "damaged/"
    dprofile = d + "Users/sample/"
    dfolder = dprofile + "AppData/Roaming/Microsoft/Protect/" + SAMPLE_SID + "/"
    good_mk_file = files[folder + current_guid]
    put(dfolder + current_guid, good_mk_file)
    cut_guid = new_guid()
    put(dfolder + cut_guid, master_key_file(cut_guid, 5, key_section(user_key(sha_now, SAMPLE_SID), rnd(64)))[:150])
    rounds_guid = new_guid()
    section = key_section(user_key(sha_now, SAMPLE_SID), rnd(64))
    put(dfolder + rounds_guid, master_key_file(rounds_guid, 5, section[:20] + struct.pack("<I", 0xFFFFFFFF) + section[24:]))
    flipped_guid = new_guid()
    flipped = bytearray(master_key_file(flipped_guid, 5, key_section(user_key(sha_now, SAMPLE_SID), rnd(64))))
    flipped[-1] ^= 0xFF
    put(dfolder + flipped_guid, bytes(flipped))
    put(dfolder + new_guid(), b"\0" * 64)
    put(dfolder + "Preferred", preferred(new_guid(), FILETIME_2026))
    put(dprofile + "AppData/Roaming/Microsoft/Protect/CREDHIST", files[user_protect + "CREDHIST"][:-30])
    dcred = dprofile + "AppData/Local/Microsoft/Credentials/"
    good = credential_file(blob(current_mk, current_guid, credential_plain(1, 2, FILETIME_2026, "LegacyGeneric:target=sample/damaged", "sample", utf16("Damaged-Secret"))))
    put(dcred + "D0000000000000000000000000000001", good[:100])
    signed = bytearray(good)
    signed[-3] ^= 0xFF
    put(dcred + "D0000000000000000000000000000002", bytes(signed))
    put(dcred + "D0000000000000000000000000000003", b"\1\0\0\0" + b"\xff" * 8)
    dvault = dprofile + "AppData/Local/Microsoft/Vault/" + vault_guid + "/"
    put(dvault + "Policy.vpol", files[vault + "Policy.vpol"][:120])
    put(dvault + "CUT0000000000000000000000000000000000000.vcrd", files[next(k for k in files if k.startswith(vault) and k.endswith(".vcrd"))][:70])
    put(dprofile + "AppData/Local/Google/Chrome/User Data/Local State", b'{"os_crypt": {"encrypted_key": "not base64!"')
    put(dprofile + "AppData/Local/Microsoft/Edge/User Data/Local State", b'{"os_crypt": {"encrypted_key": "' + base64.b64encode(b"XXXXX" + rnd(40)) + b'"}}')
    dwifi = d + "ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}/"
    put(dwifi + "{0D000000-0000-4000-8000-000000000001}.xml", wifi_profile("Cut-WiFi", "WPA2PSK", "AES", "passPhrase", True, wifi_blob.hex().upper())[:300])
    put(dwifi + "{0D000000-0000-4000-8000-000000000002}.xml", wifi_profile("Bad-Hex-WiFi", "WPA2PSK", "AES", "passPhrase", True, "XYZ"))

    # --- a second computer, B: another "sample" profile with its own SID, a Windows Vista style
    # CREDHIST entry (SHA-1 and 3DES, padded to 8 bytes) and secrets whose encoding matters ----
    profile_b = "B/Users/sample/"
    protect_b = profile_b + "AppData/Roaming/Microsoft/Protect/"
    sha_b_old, nt_b_old = sha1(utf16(PASSWORD_B_OLD)), nt_hash(PASSWORD_B_OLD)
    sha_b = sha1(utf16(PASSWORD_B))
    credhist_b = [new_guid(), new_guid()]
    put(protect_b + "CREDHIST", credhist_file(credhist_b[0], [credhist_entry_alg(user_key(sha_b, SAMPLE_B_SID), SAMPLE_B_SID, sha_b_old, nt_b_old, credhist_b[1], CALG_SHA1, CALG_3DES)]))
    folder_b = protect_b + SAMPLE_B_SID + "/"
    current_b_guid, old_b_guid = new_guid(), new_guid()
    current_b_mk, old_b_mk = rnd(64), rnd(64)
    put(folder_b + current_b_guid, master_key_file(current_b_guid, 5, key_section(user_key(sha_b, SAMPLE_B_SID), current_b_mk), filler_section(), credhist_b[1]))
    # still under the Windows Vista password: only the CREDHIST entry opens it
    put(folder_b + old_b_guid, master_key_file(old_b_guid, 5, key_section(user_key(sha_b_old, SAMPLE_B_SID), old_b_mk, CALG_HMAC, CALG_3DES, 4000), filler_section(), credhist_b[0]))
    put(folder_b + "Preferred", preferred(current_b_guid, FILETIME_2026 + 90 * 864_000_000_000))

    def cred_b(mk, mk_guid, plain, **algorithms):
        put(profile_b + local + rnd(16).hex().upper(), credential_file(blob(mk, mk_guid, plain, "Local Credential Data\r\n", flags=0x20000000, **algorithms)))

    # Domain passwords are UTF-16LE; these two are valid UTF-8 as well ("B0D0F0H0J0" and "qgq\\").
    cred_b(current_b_mk, current_b_guid, credential_plain(2, 2, FILETIME_2026 + 300, "Domain:target=nas.example.test", "EXAMPLE\\sample", utf16("あいうえお")))
    cred_b(current_b_mk, current_b_guid, credential_plain(4, 2, FILETIME_2026 + 310, "Domain:target=TERMSRV/rdp-b.example.test", "EXAMPLE\\sample", utf16("東山")))
    # a generic credential in UTF-8 that also reads as UTF-16LE text, as a Git credential helper writes
    cred_b(current_b_mk, current_b_guid, credential_plain(1, 2, FILETIME_2026 + 320, "git:https://git.example.test", "sample", b"gho-Token-B-2026"))
    # a Windows Vista style blob (3DES and SHA-1) under the old master key
    cred_b(old_b_mk, old_b_guid, credential_plain(1, 2, FILETIME_2026 + 330, "LegacyGeneric:target=sample/vista", "sample-vista", utf16("Vista-Secret-8")), cipher_alg=CALG_3DES, hash_alg=CALG_SHA1)
    vault_b = profile_b + "AppData/Local/Microsoft/Vault/" + vault_guid + "/"
    key1_b, key2_b = rnd(16), rnd(32)
    put(vault_b + "Policy.vpol", vault_policy(vault_guid, "Web Credentials", blob(current_b_mk, current_b_guid, vault_keys(key1_b, key2_b))))
    put(vault_b + web_schema + ".vsch", vault_schema(web_schema, "Windows Web Password Credential"))
    put(vault_b + rnd(20).hex().upper() + ".vcrd", vault_credential(web_schema, FILETIME_2026 + 340, key1_b, key2_b, "https://intranet.example.test/", "sample@example.test", utf16("東山\0")))

    for relative, data in sorted(files.items()):
        write(out, relative, data)
    with open(os.path.join(out, "keys.json"), "w") as f:
        json.dump(
            {
                "sample": {"sid": SAMPLE_SID, "passwords_oldest_first": [PASSWORD_OLDEST, PASSWORD_OLD, PASSWORD]},
                "domainuser": {"sid": DOMAIN_SID, "password": DOMAIN_PASSWORD, "nt_hash": nt_hash(DOMAIN_PASSWORD).hex()},
                "legacyuser": {"sid": LEGACY_SID, "password": LEGACY_PASSWORD, "nt_hash": nt_hash(LEGACY_PASSWORD).hex()},
                "sample_b": {"sid": SAMPLE_B_SID, "passwords_oldest_first": [PASSWORD_B_OLD, PASSWORD_B]},
                "dpapi_system": secrets["DPAPI_SYSTEM"],
                "dpapi_system_old": dpapi_old[4:].hex(),
                "domain_backup_key_guid": backup_guid,
                "browser_key": browser_key.hex(),
                "master_keys": {
                    current_guid: current_mk.hex(),
                    legacy_guid: legacy_mk.hex(),
                    oldest_guid: oldest_mk.hex(),
                    domain_guid: domain_mk.hex(),
                    machine_guid: machine_mk.hex(),
                    old_machine_guid: old_machine_mk.hex(),
                    system_user_guid: system_user_mk.hex(),
                    current_b_guid: current_b_mk.hex(),
                    old_b_guid: old_b_mk.hex(),
                },
                "vault_keys": [key1.hex(), key2.hex()],
                "vault_keys_b": [key1_b.hex(), key2_b.hex()],
            },
            f,
            indent=2,
            sort_keys=True,
        )
        f.write("\n")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
