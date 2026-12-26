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

"""Write the rows of the synthetic AD CS database for CertLogGen.exe.

The tables and columns are those of a Windows Server 2019 CA database (fox-it/dissect.database's
public `CertLog.edb`): same names, types, code pages, sizes, flags and indexes. The content is made
up: the domain example.test (NetBIOS name EXAMPLE), the CA EXAMPLE-CA on host01, the users analyst,
operator and administrator, the computers HOST01$ and HOST02$, and SIDs of the made-up domain
S-1-5-21-1111111111-2222222222-3333333333. The certificates and keys are generated here and sign
nothing real.

Phase 1 is written and the database shut down cleanly; phase 2 is written after attaching it again
and is left only in the transaction logs when the generator kills its own process.

Needs the `cryptography` package. Run: python3 make_rows.py <out-dir>
Writes <out-dir>/rows.txt (CertLogGen.exe's input) and <out-dir>/model.json (the planned
requests; ESE's autoincrement may give some of them another RequestID).
"""

import datetime
import hashlib
import ipaddress
import json
import os
import struct
import sys

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import rsa
from cryptography.x509.oid import NameOID, ObjectIdentifier

EPOCH = datetime.datetime(1601, 1, 1, tzinfo=datetime.timezone.utc)
DOMAIN_SID = "S-1-5-21-1111111111-2222222222-3333333333"
SIDS = {
    "administrator": f"{DOMAIN_SID}-500",
    "HOST01$": f"{DOMAIN_SID}-1000",
    "analyst": f"{DOMAIN_SID}-1105",
    "HOST02$": f"{DOMAIN_SID}-1106",
    "operator": f"{DOMAIN_SID}-1107",
}
VULN_OID = "1.3.6.1.4.1.311.21.8.1111111.2222222.3333333.4444444.5555555.11.6666666.7777777"
ANY_OID = "1.3.6.1.4.1.311.21.8.1111111.2222222.3333333.4444444.5555555.12.6666666.8888888"

# --- the schema of the public CertLog.edb (Windows Server 2019) --------------------------------
# (name, coltyp, cbMax, codepage, catalog flags); coltyp 4 Long, 8 DateTime, 10 Text,
# 11 LongBinary, 12 LongText; flags 0x4 autoincrement, 0x1000 compressed.
L, DT, T, LB, LT = 4, 8, 10, 11, 12
NAME_COLUMNS = [
    ("$Country", LT, 8192, 1200, 0), ("$Organization", LT, 8192, 1200, 0),
    ("$OrganizationalUnit", LT, 8192, 1200, 0), ("$CommonName", LT, 8192, 1200, None),
    ("$Locality", LT, 8192, 1200, 0), ("$StateOrProvince", LT, 8192, 1200, 0),
    ("$Title", LT, 8192, 1200, 0), ("$GivenName", LT, 8192, 1200, 0),
    ("$Initials", LT, 8192, 1200, 0), ("$SurName", LT, 8192, 1200, 0),
    ("$DomainComponent", LT, 8192, 1200, 0), ("$EMail", LT, 8192, 1200, None),
    ("$StreetAddress", LT, 8192, 1200, 0), ("$UnstructuredName", LT, 8192, 1200, 0),
    ("$UnstructuredAddress", LT, 8192, 1200, 0), ("$DeviceSerialNumber", LT, 8192, 1200, 0),
]


def name_columns(compressed):
    """The subject columns; `compressed` names those that are compressed in this table."""
    return [(n, t, s, cp, 0x1000 if n in compressed else 0) for n, t, s, cp, _ in NAME_COLUMNS]


SCHEMA = [
    ("Certificates", [
        ("RequestID", L, 0, 0, 0), ("EnrollmentFlags", L, 0, 0, 0), ("GeneralFlags", L, 0, 0, 0),
        ("PrivateKeyFlags", L, 0, 0, 0), ("IssuerNameID", L, 0, 0, 0), ("NotBefore", DT, 0, 0, 0),
        ("NotAfter", DT, 0, 0, 0), ("PublicKeyLength", L, 0, 0, 0),
        ("PublishExpiredCertInCRL", L, 0, 0, 0),
        ("$CertificateHash2", T, 128, 1200, 0), ("$CertificateTemplate", T, 254, 1200, 0),
        ("$SerialNumber", T, 128, 1200, 0), ("$SubjectKeyIdentifier", T, 128, 1200, 0),
        ("$PublicKeyAlgorithm", T, 254, 1200, 0),
        ("RawCertificate", LB, 16384, 0, 0x1000), ("PublicKey", LB, 4096, 0, 0),
        ("PublicKeyParams", LB, 4096, 0, 0), ("$UPN", LT, 2048, 1200, 0x1000),
        ("$DistinguishedName", LT, 8192, 1200, 0x1000), ("RawName", LB, 4096, 0, 0),
    ] + name_columns({"$CommonName", "$EMail"}), [
        ("CertificateReqIdIndex", ["RequestID"], "primary"),
        ("$CertificateHashIndex", ["$CertificateHash2"], ""),
        ("$CertificateTemplateIndex", ["$CertificateTemplate"], ""),
        ("$CertificateSerialNumberIndex2", ["$SerialNumber"], ""),
        ("CertificateNotAfterIndex", ["NotAfter"], ""),
        ("SubjectKeyIndentifierIndex", ["$SubjectKeyIdentifier"], ""),
        ("$CertificateUPNIndex", ["$UPN"], ""),
        ("$CertificateCommonNameIndex", ["$CommonName"], ""),
    ]),
    ("Requests", [
        ("RequestID", L, 0, 0, 0x4), ("RequestType", L, 0, 0, 0), ("RequestFlags", L, 0, 0, 0),
        ("StatusCode", L, 0, 0, 0), ("Disposition", L, 0, 0, 0), ("SubmittedWhen", DT, 0, 0, 0),
        ("ResolvedWhen", DT, 0, 0, 0), ("RevokedWhen", DT, 0, 0, 0),
        ("RevokedEffectiveWhen", DT, 0, 0, 0), ("RevokedReason", L, 0, 0, 0),
        ("$EndorsementKeyHash", T, 144, 1200, 0), ("$EndorsementCertificateHash", T, 144, 1200, 0),
        ("RawRequest", LB, 65536, 0, 0x1000), ("RawArchivedKey", LB, 65536, 0, 0),
        ("$KeyRecoveryHashes", LT, 8192, 1200, 0x1000), ("RawOldCertificate", LB, 16384, 0, 0x1000),
        ("$RequestAttributes", LT, 32768, 1200, 0x1000),
        ("$DispositionMessage", LT, 8192, 1200, 0x1000), ("$RequesterName", LT, 2048, 1200, 0),
        ("$CallerName", LT, 2048, 1200, 0), ("$SignerPolicies", LT, 8192, 1200, 0),
        ("$SignerApplicationPolicies", LT, 8192, 1200, 0),
        ("$DistinguishedName", LT, 8192, 1200, 0), ("RawName", LB, 4096, 0, 0),
    ] + name_columns(set()) + [
        ("AttestationChallenge", LB, 4096, 0, 0x1000), ("RawPrecertificate", LB, 16384, 0, 0x1000),
    ], [
        ("RequestReqIdIndex", ["RequestID"], "primary"),
        ("RequestDispositionIndex", ["Disposition"], ""),
        ("RequestSubmittedWhenIndex", ["SubmittedWhen"], ""),
        ("RequestResolvedWhenIndex", ["ResolvedWhen"], ""),
        ("RequestRevokedEffectiveWhenIndex", ["RevokedEffectiveWhen"], ""),
        ("$RequestRequesterNameIndex", ["$RequesterName"], ""),
        ("$RequestCallerNameIndex", ["$CallerName"], ""),
        ("$EndorsementKeyHashIndex", ["$EndorsementKeyHash"], ""),
        ("$EndorsementCertificateHashIndex", ["$EndorsementCertificateHash"], ""),
    ]),
    ("RequestAttributes", [
        ("RequestID", L, 0, 0, 0), ("$AttributeName", T, 254, 1200, 0),
        ("$AttributeValue", LT, 8192, 1200, 0x1000),
    ], [
        ("AttributeReqIdIndex", ["RequestID"], ""),
        ("$AttributeReqIdNameIndex", ["RequestID", "$AttributeName"], ""),
    ]),
    ("CertificateExtensions", [
        ("RequestID", L, 0, 0, 0), ("ExtensionFlags", L, 0, 0, 0),
        ("$ExtensionName", T, 254, 1200, 0), ("ExtensionRawValue", LB, 4096, 0, 0),
    ], [
        ("ExtensionReqIdIndex", ["RequestID"], ""),
        ("$ExtensionReqIdNameIndex", ["RequestID", "$ExtensionName"], ""),
    ]),
    ("CRLs", [
        ("RowId", L, 0, 0, 0x4), ("Number", L, 0, 0, 0), ("MinBase", L, 0, 0, 0),
        ("NameId", L, 0, 0, 0), ("Count", L, 0, 0, 0), ("ThisUpdate", DT, 0, 0, 0),
        ("NextUpdate", DT, 0, 0, 0), ("ThisPublish", DT, 0, 0, 0), ("NextPublish", DT, 0, 0, 0),
        ("Effective", DT, 0, 0, 0), ("PropgationComplete", DT, 0, 0, 0),
        ("CRLLastPublished", DT, 0, 0, 0), ("CRLPublishAttempts", L, 0, 0, 0),
        ("CRLPublishFlags", L, 0, 0, 0), ("CRLPublishStatusCode", L, 0, 0, 0),
        ("$CRLPublishError", LT, 8192, 1200, 0), ("RawCRL", LB, 536870912, 0, 0),
    ], [
        ("CRLRowIdIndex", ["RowId"], "primary"),
        ("CRLCRLNumberIndex", ["Number"], ""),
        ("CRLCRLNextUpdateIndex", ["NextUpdate"], ""),
        ("CRLCRLNextPublishIndex", ["NextPublish"], ""),
        ("CRLCRLPropagationCompleteIndex", ["PropgationComplete"], ""),
        ("CRLLastPublishedIndex", ["CRLLastPublished"], ""),
        ("CRLPublishAttemptsIndex", ["CRLPublishAttempts"], ""),
        ("CRLPublishStatusCodeIndex", ["CRLPublishStatusCode"], ""),
    ]),
]
TYPES = {t: {c[0]: c[1] for c in cols} for t, cols, _ in SCHEMA}

# --- encoding ------------------------------------------------------------------------------------


def ticks(text):
    """An ISO 8601 UTC time as FILETIME ticks."""
    t = datetime.datetime.fromisoformat(text.replace("Z", "+00:00"))
    delta = t - EPOCH
    return (delta.days * 86400 + delta.seconds) * 10_000_000 + delta.microseconds * 10


def der_len(n):
    if n < 0x80:
        return bytes([n])
    body = n.to_bytes((n.bit_length() + 7) // 8, "big")
    return bytes([0x80 | len(body)]) + body


def tlv(tag, body):
    return bytes([tag]) + der_len(len(body)) + body


def encode_oid(dotted):
    parts = [int(p) for p in dotted.split(".")]
    out = bytearray([40 * parts[0] + parts[1]])
    for p in parts[2:]:
        chunk = [p & 0x7F]
        p >>= 7
        while p:
            chunk.append(0x80 | (p & 0x7F))
            p >>= 7
        out.extend(reversed(chunk))
    return tlv(0x06, bytes(out))


def sid_extension(sid):
    """szOID_NTDS_CA_SECURITY_EXT: GeneralNames with one otherName 1.3.6.1.4.1.311.25.2.1 whose
    value is the SID as text in an OCTET STRING."""
    other = encode_oid("1.3.6.1.4.1.311.25.2.1") + tlv(0xA0, tlv(0x04, sid.encode("ascii")))
    return tlv(0x30, tlv(0xA0, other))


def template_extension(oid, major, minor):
    """szOID_CERTIFICATE_TEMPLATE: the template's OID and version."""
    return tlv(0x30, encode_oid(oid) + tlv(0x02, bytes([major])) + tlv(0x02, bytes([minor])))


def template_name_extension(name):
    """szOID_ENROLL_CERTTYPE_EXTENSION: a version 1 template's name as a BMPString."""
    return tlv(0x1E, name.encode("utf-16-be"))


def application_policies(oids):
    """szOID_APPLICATION_CERT_POLICIES: a SEQUENCE OF PolicyInformation."""
    return tlv(0x30, b"".join(tlv(0x30, encode_oid(o)) for o in oids))


def upn_name(upn):
    return x509.OtherName(
        ObjectIdentifier("1.3.6.1.4.1.311.20.2.3"), tlv(0x0C, upn.encode("utf-8"))
    )


def text(value):
    return value.encode("utf-16-le")


def long(value):
    return struct.pack("<i", value if value < 0x80000000 else value - 0x100000000)


# --- certificates --------------------------------------------------------------------------------

CA_NAME = x509.Name([
    x509.NameAttribute(NameOID.DOMAIN_COMPONENT, "test"),
    x509.NameAttribute(NameOID.DOMAIN_COMPONENT, "example"),
    x509.NameAttribute(NameOID.COMMON_NAME, "EXAMPLE-CA"),
])
CA_KEY = rsa.generate_private_key(public_exponent=65537, key_size=2048)
EKU = {
    "server": "1.3.6.1.5.5.7.3.1", "client": "1.3.6.1.5.5.7.3.2", "email": "1.3.6.1.5.5.7.3.4",
    "efs": "1.3.6.1.4.1.311.10.3.4", "smartcard": "1.3.6.1.4.1.311.20.2.2",
    "any": "2.5.29.37.0",
}


def serial(request_id):
    """A made-up 16-byte serial number. (AD CS puts the request ID in its serials; these don't,
    because ESE picks the final request IDs.)"""
    return int.from_bytes(hashlib.sha256(f"serial-{request_id}".encode()).digest()[:16], "big") >> 1


def make_ca():
    now = datetime.datetime(2026, 11, 2, 8, 50, 0, tzinfo=datetime.timezone.utc)
    ski = x509.SubjectKeyIdentifier.from_public_key(CA_KEY.public_key())
    cert = (
        x509.CertificateBuilder()
        .subject_name(CA_NAME).issuer_name(CA_NAME)
        .public_key(CA_KEY.public_key())
        .serial_number(int.from_bytes(hashlib.sha256(b"ca").digest()[:16], "big") >> 1)
        .not_valid_before(now)
        .not_valid_after(now.replace(year=2031))
        .add_extension(x509.KeyUsage(True, False, False, False, False, True, True, False, False), False)
        .add_extension(x509.BasicConstraints(ca=True, path_length=None), True)
        .add_extension(ski, False)
        .add_extension(x509.UnrecognizedExtension(ObjectIdentifier("1.3.6.1.4.1.311.21.1"), b"\x02\x01\x00"), False)
        .sign(CA_KEY, hashes.SHA256())
    )
    return cert


CA_CERT = make_ca()
CA_SKI = CA_CERT.extensions.get_extension_for_class(x509.SubjectKeyIdentifier).value


def subject_name(cn, ou=None, dcs=False):
    attrs = []
    if dcs:
        attrs += [x509.NameAttribute(NameOID.DOMAIN_COMPONENT, "test"),
                  x509.NameAttribute(NameOID.DOMAIN_COMPONENT, "example")]
    if ou:
        attrs.append(x509.NameAttribute(NameOID.ORGANIZATIONAL_UNIT_NAME, ou))
    attrs.append(x509.NameAttribute(NameOID.COMMON_NAME, cn))
    return x509.Name(attrs)


def windows_dn(name):
    """A Name as AD CS stores it in $DistinguishedName: most specific first, ', ' between."""
    short = {NameOID.COMMON_NAME: "CN", NameOID.ORGANIZATIONAL_UNIT_NAME: "OU",
             NameOID.DOMAIN_COMPONENT: "DC"}
    return ", ".join(f"{short[a.oid]}={a.value}" for a in reversed(list(name)))


def make_leaf(spec, key):
    """A certificate issued by EXAMPLE-CA, and its extensions as (OID, critical, DER)."""
    exts = []
    san = []
    for kind, value in spec.get("san", []):
        if kind == "upn":
            san.append(upn_name(value))
        elif kind == "dns":
            san.append(x509.DNSName(value))
        elif kind == "email":
            san.append(x509.RFC822Name(value))
        elif kind == "url":
            san.append(x509.UniformResourceIdentifier(value))
        elif kind == "ip":
            san.append(x509.IPAddress(ipaddress.ip_address(value)))
    builder = (
        x509.CertificateBuilder()
        .subject_name(spec["subject"]).issuer_name(CA_NAME)
        .public_key(key.public_key())
        .serial_number(serial(spec["id"]))
        .not_valid_before(datetime.datetime.fromisoformat(spec["not_before"].replace("Z", "+00:00")))
        .not_valid_after(datetime.datetime.fromisoformat(spec["not_after"].replace("Z", "+00:00")))
    )
    if san:
        builder = builder.add_extension(x509.SubjectAlternativeName(san), False)
    builder = builder.add_extension(x509.SubjectKeyIdentifier.from_public_key(key.public_key()), False)
    builder = builder.add_extension(x509.AuthorityKeyIdentifier(CA_SKI.digest, None, None), False)
    if "template_name" in spec:
        builder = builder.add_extension(x509.UnrecognizedExtension(
            ObjectIdentifier("1.3.6.1.4.1.311.20.2"), template_name_extension(spec["template_name"])), False)
    if "template_oid" in spec:
        builder = builder.add_extension(x509.UnrecognizedExtension(
            ObjectIdentifier("1.3.6.1.4.1.311.21.7"), template_extension(spec["template_oid"], 100, 4)), False)
    if spec.get("ca"):
        builder = builder.add_extension(x509.BasicConstraints(ca=True, path_length=None), True)
    else:
        builder = builder.add_extension(x509.BasicConstraints(ca=False, path_length=None), True)
    builder = builder.add_extension(x509.KeyUsage(True, False, True, False, False, False, False, False, False), True)
    if spec.get("eku"):
        builder = builder.add_extension(
            x509.ExtendedKeyUsage([ObjectIdentifier(EKU[e]) for e in spec["eku"]]), False)
    if spec.get("app_policies"):
        builder = builder.add_extension(x509.UnrecognizedExtension(
            ObjectIdentifier("1.3.6.1.4.1.311.21.10"),
            application_policies([EKU[e] for e in spec["app_policies"]])), False)
    if spec.get("sid"):
        builder = builder.add_extension(x509.UnrecognizedExtension(
            ObjectIdentifier("1.3.6.1.4.1.311.25.2"), sid_extension(spec["sid"])), False)
    cert = builder.sign(CA_KEY, hashes.SHA256())
    for ext in cert.extensions:
        exts.append((ext.oid.dotted_string, ext.critical, ext.value.public_bytes()))
    return cert, exts


def make_csr(spec, key):
    builder = x509.CertificateSigningRequestBuilder().subject_name(spec["request_subject"])
    return builder.sign(key, hashes.SHA256()).public_bytes(serialization.Encoding.DER)


# --- the requests --------------------------------------------------------------------------------

USER_TEMPLATE = {"template_name": "User", "eku": ["efs", "email", "client"]}


def user(account, upn=True, **more):
    spec = {
        "requester": f"EXAMPLE\\{account}",
        "subject": subject_name(account, "Staff", True),
        "request_subject": subject_name(account),
        "template": "User",
        "upn_column": f"{account}@example.test",
        "sid": SIDS[account],
        **USER_TEMPLATE,
    }
    if upn:
        spec["san"] = [("upn", f"{account}@example.test")]
    spec.update(more)
    return spec


def machine(account, dns, **more):
    host = account.rstrip("$").lower()
    spec = {
        "requester": f"EXAMPLE\\{account}",
        "subject": subject_name(f"{host}.example.test"),
        "request_subject": x509.Name([]),
        "template": "Machine",
        "template_name": "Machine",
        "upn_column": f"{account}@example.test",
        "san": [("dns", dns)],
        "sid": SIDS[account],
        "eku": ["client", "server"],
        "attributes": [("RequestOSVersion", "10.0.26100.2"),
                       ("RequestCSPProvider", "Microsoft Software Key Storage Provider"),
                       ("rmd", f"{host}.example.test"), ("ccm", f"{host}.example.test"),
                       ("cdc", "host01.example.test")],
        "request_type": 0x40100,
    }
    spec.update(more)
    return spec


ISSUED = "Issued"
PHASE1 = [
    # 1: the CA's own certificate, imported when the CA was installed
    {"kind": "ca"},
    # 2: the CA host's computer certificate
    machine("HOST01$", "host01.example.test"),
    # 3: analyst's own user certificate, with an email address
    user("analyst", san=[("upn", "analyst@example.test"), ("email", "analyst@example.test")]),
    # 4: administrator's own user certificate
    user("administrator"),
    # 5: ESC1: analyst asks a template that lets the enrollee supply the subject for administrator's
    #    UPN and SID (strong mapping in the SAN URL); the CA adds no SID extension
    {
        "requester": "EXAMPLE\\analyst", "subject": subject_name("analyst"),
        "request_subject": subject_name("analyst"), "template": VULN_OID,
        "template_attribute": "VulnLogon", "template_oid": VULN_OID,
        "san": [("upn", "administrator@example.test"),
                ("url", f"tag:microsoft.com,2022-09-14:sid:{SIDS['administrator']}")],
        "san_attribute": f"upn=administrator@example.test&url=tag:microsoft.com,2022-09-14:sid:{SIDS['administrator']}",
        "eku": ["client"], "app_policies": ["client"],
    },
    # 6: a web server certificate a user requested for a host name: no client authentication
    {
        "requester": "EXAMPLE\\analyst", "subject": subject_name("www.example.test"),
        "request_subject": subject_name("www.example.test"), "template": "WebServer",
        "template_name": "WebServer", "san": [("dns", "www.example.test"), ("ip", "192.0.2.10")],
        "eku": ["server"],
    },
    # 7: HOST02$ gets a computer certificate with HOST01's DNS name
    machine("HOST02$", "host01.example.test"),
    # 8: a SubCA request for administrator's UPN, held pending (issued in phase 2)
    {
        "requester": "EXAMPLE\\analyst", "subject": subject_name("analyst"),
        "request_subject": subject_name("analyst"), "template": "SubCA",
        "template_attribute": "SubCA", "pending": True,
        "san": [("upn", "administrator@example.test")], "template_name": "SubCA", "ca": True,
    },
    # 9: a request that failed
    {
        "requester": "EXAMPLE\\analyst", "subject": subject_name("analyst"),
        "request_subject": subject_name("analyst"), "template": None, "failed": True,
    },
    # 10: a request an administrator denied
    user("analyst", denied=True, template_attribute="User"),
    # 11: enrollment on behalf of analyst by the enrollment agent operator
    user("analyst", caller="EXAMPLE\\operator", template="SmartcardLogon",
         template_name="SmartcardLogon", eku=["smartcard", "client"]),
    # 12: analyst's own UPN and SID extension, with administrator's SID in the SAN URL
    user("analyst", san=[("upn", "analyst@example.test"),
                         ("url", f"tag:microsoft.com,2022-09-14:sid:{SIDS['administrator']}")]),
    # 13: Any Purpose to administrator's UPN
    {
        "requester": "EXAMPLE\\analyst", "subject": subject_name("analyst"),
        "request_subject": subject_name("analyst"), "template": ANY_OID,
        "template_attribute": "AnyPurposeLogon", "template_oid": ANY_OID,
        "san": [("upn", "administrator@example.test")],
        "san_attribute": "upn=administrator@example.test", "eku": ["any"],
    },
]
PHASE2_NEW = [
    # 14: analyst's renewed user certificate
    user("analyst"),
    # 15: a SAN request attribute the CA did not honor
    user("analyst", san_attribute="upn=administrator@example.test", template_attribute="User"),
    # 16: operator's certificate without a SID extension, naming another domain's RID 500 account
    user("operator", sid=None, san=[
        ("upn", "operator@example.test"),
        ("url", "tag:microsoft.com,2022-09-14:sid:S-1-5-21-4444444444-5555555555-6666666666-500"),
    ]),
]


def build():
    rows = []  # ("I", table, {column: bytes}) or ("U", table, request_id, {column: bytes})
    model = []
    t0 = datetime.datetime(2026, 11, 2, 9, 0, 0, 123000, tzinfo=datetime.timezone.utc)

    def iso(t):
        return t.isoformat(timespec="microseconds").replace("+00:00", "Z")

    def put(table, values):
        enc = {}
        for column, value in values.items():
            if value is None:
                continue
            kind = TYPES[table][column]
            if kind == L:
                enc[column] = long(value)
            elif kind == DT:
                enc[column] = struct.pack("<Q", ticks(value))
            elif kind in (T, LT):
                enc[column] = text(value)
            else:
                enc[column] = value
        return enc

    def name_values(name):
        out = {"$DistinguishedName": windows_dn(name) or None, "RawName": name.public_bytes()}
        cns = [a.value for a in name if a.oid == NameOID.COMMON_NAME]
        ous = [a.value for a in name if a.oid == NameOID.ORGANIZATIONAL_UNIT_NAME]
        dcs = [a.value for a in name if a.oid == NameOID.DOMAIN_COMPONENT]
        if cns:
            out["$CommonName"] = "\n".join(reversed(cns))
        if ous:
            out["$OrganizationalUnit"] = "\n".join(reversed(ous))
        if dcs:
            out["$DomainComponent"] = "\n".join(dcs)
        return out

    def request(spec, rid, when, phase):
        key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
        submitted = iso(when)
        resolved = iso(when + datetime.timedelta(milliseconds=15))
        spec = dict(spec)
        spec["id"] = rid
        spec["not_before"] = iso((when - datetime.timedelta(minutes=10)).replace(microsecond=0))
        spec["not_after"] = iso((when - datetime.timedelta(minutes=10)).replace(microsecond=0, year=when.year + 1))
        caller = spec.get("caller", spec["requester"])
        attrs = list(spec.get("attributes", []))
        if spec.get("template_attribute"):
            attrs.insert(0, ("CertificateTemplate", spec["template_attribute"]))
        if spec.get("san_attribute"):
            attrs.append(("SAN", spec["san_attribute"]))
        if spec.get("failed"):
            disposition, status, message = 30, 0x80094801, (
                "Error Parsing Request  The request contains no certificate template information. "
                "0x80094801 (-2146875391 CERTSRV_E_NO_CERT_TYPE)")
        elif spec.get("denied"):
            disposition, status, message = 31, 0x80094014, "Denied by EXAMPLE\\administrator"
        elif spec.get("pending"):
            disposition, status, message = 9, 0, "Taken Under Submission"
        else:
            disposition, status, message = 20, 0, ISSUED
        req = {
            "RequestType": spec.get("request_type", 0x100), "RequestFlags": 0x24,
            "StatusCode": status, "Disposition": disposition, "SubmittedWhen": submitted,
            "ResolvedWhen": None if disposition == 9 else resolved,
            "RawRequest": make_csr(spec, key),
            "$RequestAttributes": "\n".join(f"{n}:{v}" for n, v in attrs) or None,
            "$DispositionMessage": message, "$RequesterName": spec["requester"],
            "$CallerName": caller,
        }
        req.update(name_values(spec["request_subject"]))
        rows.append(("I", "Requests", put("Requests", req), rid))
        for n, v in attrs:
            rows.append(("I", "RequestAttributes",
                         put("RequestAttributes", {"RequestID": rid, "$AttributeName": n, "$AttributeValue": v})))
        pub = key.public_key().public_bytes(serialization.Encoding.DER, serialization.PublicFormat.PKCS1)
        cert_values = {
            "RequestID": rid, "NotBefore": spec["not_before"], "NotAfter": spec["not_after"],
            "PublicKeyLength": 2048, "$PublicKeyAlgorithm": "1.2.840.113549.1.1.1",
            "PublicKey": pub, "PublicKeyParams": b"\x05\x00",
            "$CertificateTemplate": spec.get("template"),
        }
        cert, exts = make_leaf(spec, key) if spec.get("template") or spec.get("san") else (None, [])
        issued = disposition == 20
        if cert is not None:
            ski = cert.extensions.get_extension_for_class(x509.SubjectKeyIdentifier).value.digest
            cert_values["$SubjectKeyIdentifier"] = " ".join(f"{b:02x}" for b in ski)
            cert_values["$CommonName"] = [a.value for a in spec["subject"] if a.oid == NameOID.COMMON_NAME][0]
        if issued:
            der = cert.public_bytes(serialization.Encoding.DER)
            cert_values.update({
                "EnrollmentFlags": 0x29, "GeneralFlags": 0x1023A, "PrivateKeyFlags": 0x10,
                "IssuerNameID": 0, "PublishExpiredCertInCRL": 0,
                "$CertificateHash2": " ".join(f"{b:02x}" for b in hashlib.sha1(der).digest()),
                "$SerialNumber": f"{cert.serial_number:x}" if len(f"{cert.serial_number:x}") % 2 == 0 else f"0{cert.serial_number:x}",
                "RawCertificate": der, "$UPN": spec.get("upn_column"),
                # Cut short like the CA's not-before and not-after columns.
                "NotBefore": spec["not_before"], "NotAfter": spec["not_after"],
            })
            cert_values.update(name_values(spec["subject"]))
        rows.append(("I", "Certificates", put("Certificates", cert_values)))
        for oid, critical, value in exts:
            # Policy-module extensions, or the request's for a request not issued (disabled).
            flags = 0x20000 | (1 if critical else 0)
            if not issued:
                if oid != "2.5.29.17":
                    continue
                flags = 0x10002
            rows.append(("I", "CertificateExtensions",
                         put("CertificateExtensions", {"RequestID": rid, "ExtensionFlags": flags,
                                                       "$ExtensionName": oid, "ExtensionRawValue": value})))
        model.append({"RequestID": rid, "phase": phase, "Disposition": disposition,
                      "Requester": spec["requester"], "Caller": caller,
                      "Serial": f"{cert.serial_number:x}" if issued else None})
        return spec, key

    def ca_request(rid, when):
        der = CA_CERT.public_bytes(serialization.Encoding.DER)
        req = {"RequestFlags": 4, "StatusCode": 0, "Disposition": 15, "SubmittedWhen": iso(when),
               "ResolvedWhen": iso(when), "$RequesterName": "EXAMPLE\\HOST01$",
               "$CallerName": "EXAMPLE\\HOST01$"}
        req.update(name_values(CA_NAME))
        rows.append(("I", "Requests", put("Requests", req), rid))
        pub = CA_KEY.public_key().public_bytes(serialization.Encoding.DER, serialization.PublicFormat.PKCS1)
        values = {"RequestID": rid, "IssuerNameID": 0, "NotBefore": iso(CA_CERT.not_valid_before_utc),
                  "NotAfter": iso(CA_CERT.not_valid_after_utc), "PublicKeyLength": 2048,
                  "PublishExpiredCertInCRL": 1,
                  "$CertificateHash2": " ".join(f"{b:02x}" for b in hashlib.sha1(der).digest()),
                  "$SerialNumber": f"{CA_CERT.serial_number:032x}",
                  "$SubjectKeyIdentifier": " ".join(f"{b:02x}" for b in CA_SKI.digest),
                  "$PublicKeyAlgorithm": "1.2.840.113549.1.1.1", "RawCertificate": der,
                  "PublicKey": pub, "PublicKeyParams": b"\x05\x00"}
        values.update(name_values(CA_NAME))
        rows.append(("I", "Certificates", put("Certificates", values)))
        for ext in CA_CERT.extensions:
            rows.append(("I", "CertificateExtensions", put("CertificateExtensions", {
                "RequestID": rid, "ExtensionFlags": 0x60000 | (1 if ext.critical else 0),
                "$ExtensionName": ext.oid.dotted_string, "ExtensionRawValue": ext.value.public_bytes()})))
        model.append({"RequestID": rid, "phase": 1, "Disposition": 15,
                      "Requester": "EXAMPLE\\HOST01$", "Caller": "EXAMPLE\\HOST01$",
                      "Serial": f"{CA_CERT.serial_number:032x}"})

    specs = {}
    when = t0
    for index, spec in enumerate(PHASE1, start=1):
        if spec.get("kind") == "ca":
            ca_request(index, when)
        else:
            specs[index] = request(spec, index, when, 1)
        when += datetime.timedelta(hours=7, minutes=13, seconds=29, milliseconds=211)
    # The first CRL.
    crl = (x509.CertificateRevocationListBuilder().issuer_name(CA_NAME)
           .last_update(t0).next_update(t0 + datetime.timedelta(days=7))
           .sign(CA_KEY, hashes.SHA256()))
    rows.append(("I", "CRLs", put("CRLs", {
        "Number": 1, "MinBase": 0, "NameId": 0, "Count": 0, "ThisUpdate": iso(t0),
        "NextUpdate": iso(t0 + datetime.timedelta(days=7)), "ThisPublish": iso(t0),
        "NextPublish": iso(t0 + datetime.timedelta(days=7)), "CRLLastPublished": iso(t0),
        "CRLPublishAttempts": 1, "CRLPublishFlags": 5, "CRLPublishStatusCode": 0,
        "$CRLPublishError": "-", "RawCRL": crl.public_bytes(serialization.Encoding.DER)})))
    rows.append(("PHASE", 2))
    # Phase 2, three weeks later: request 5 is revoked, request 8 is issued by an officer,
    # and two new requests arrive.
    when = datetime.datetime(2026, 12, 1, 10, 0, 0, 500000, tzinfo=datetime.timezone.utc)
    rows.append(("U", "Requests", 5, put("Requests", {
        "Disposition": 21, "RevokedWhen": iso(when), "RevokedEffectiveWhen": iso(when),
        "RevokedReason": 1})))
    model[4]["Disposition"] = 21
    when += datetime.timedelta(minutes=5)
    spec8, key8 = specs[8]
    cert8, exts8 = make_leaf(spec8, key8)
    der8 = cert8.public_bytes(serialization.Encoding.DER)
    rows.append(("U", "Requests", 8, put("Requests", {
        "Disposition": 20, "ResolvedWhen": iso(when), "$DispositionMessage": "Resubmitted by EXAMPLE\\administrator"})))
    upd = {"EnrollmentFlags": 0, "GeneralFlags": 0x101, "PrivateKeyFlags": 0, "IssuerNameID": 0,
           "PublishExpiredCertInCRL": 0, "RawCertificate": der8,
           "$CertificateHash2": " ".join(f"{b:02x}" for b in hashlib.sha1(der8).digest()),
           "$SerialNumber": f"{cert8.serial_number:x}" if len(f"{cert8.serial_number:x}") % 2 == 0 else f"0{cert8.serial_number:x}"}
    upd.update(name_values(spec8["subject"]))
    rows.append(("U", "Certificates", 8, put("Certificates", upd)))
    # The officer also set the SAN extension of the pending request (certutil -setextension),
    # which adds a row with the administrator origin.
    san8 = next(value for oid, _, value in exts8 if oid == "2.5.29.17")
    rows.append(("I", "CertificateExtensions", put("CertificateExtensions", {
        "RequestID": 8, "ExtensionFlags": 0x30000, "$ExtensionName": "2.5.29.17",
        "ExtensionRawValue": san8})))
    for oid, critical, value in exts8:
        if oid == "2.5.29.17":
            continue  # already there from the request
        rows.append(("I", "CertificateExtensions", put("CertificateExtensions", {
            "RequestID": 8, "ExtensionFlags": 0x20000 | (1 if critical else 0),
            "$ExtensionName": oid, "ExtensionRawValue": value})))
    model[7]["Disposition"] = 20
    model[7]["Serial"] = f"{cert8.serial_number:x}"
    for spec in PHASE2_NEW:
        when += datetime.timedelta(hours=1, minutes=1, seconds=1, milliseconds=1)
        rid = len(model) + 1
        request(spec, rid, when, 2)
    return rows, model


def write(rows, out):
    with open(out, "w", encoding="ascii", newline="\n") as f:
        for table, columns, indexes in SCHEMA:
            f.write(f"TABLE {table}\n")
            for name, coltyp, cbmax, cp, flags in columns:
                f.write(f"COLUMN {name} {coltyp} {cbmax} {cp} {flags}\n")
            for name, keys, kind in indexes:
                f.write(f"INDEX {name} {kind or '-'} {','.join(keys)}\n")
        f.write("PHASE 1\n")
        for row in rows:
            if row[0] == "PHASE":
                f.write(f"PHASE {row[1]}\n")
                continue
            if row[0] == "I":
                f.write(f"INSERT {row[1]}{' ' + str(row[3]) if len(row) > 3 else ''}\n")
                values = row[2]
            else:
                f.write(f"UPDATE {row[1]} {row[2]}\n")
                values = row[3]
            for column, data in values.items():
                f.write(f"SET {column} {data.hex() or '-'}\n")
            f.write("END\n")


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    rows, model = build()
    write(rows, os.path.join(out, "rows.txt"))
    with open(os.path.join(out, "model.json"), "w", encoding="utf-8") as f:
        json.dump(model, f, indent=1)
    print(f"{sum(1 for r in rows if r[0] in 'IU')} row operations, {len(model)} requests")


if __name__ == "__main__":
    main()
