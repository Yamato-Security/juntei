# DPAPI test files

Two sets: a synthetic collection that `make_synthetic.py` writes, and files Windows 11 wrote for a
temporary local account made for these tests. Both are Juntei's own test data, under the same
license as the rest of the repository. Every account, password, key and secret in them is made up.

## synthetic/

`python3 make_synthetic.py synthetic` writes it (it needs pycryptodome; with pycryptodome 4.8.1 it
writes the same bytes on every run, as its random values come from a seeded generator). The
password of each account, the master keys, `DPAPI_SYSTEM`, the vault keys and the browser key are
in `synthetic/keys.json`.

| Folder or file | What it holds |
| --- | --- |
| `C/Users/sample/AppData/Roaming/Microsoft/Protect/` | The local account `sample` (`S-1-5-21-1000000001-2000000002-3000000003-1001`), whose password went from `Sample-Pass-2024!` to `Sample-Pass-2025!` to `Sample-Pass-2026!`: a SHA-512 and AES-256 master key (in `Preferred`), a Windows Vista style HMAC-SHA-1 and 3DES key, a key still encrypted with the oldest password, and a CREDHIST file with two entries, each opened with the newer password's hash. |
| `C/Users/sample/AppData/*/Microsoft/Credentials/` | Eight Credential Manager files: generic, domain (with two attributes), domain visible (with an alias), binary, UTF-8, one under the Vista style key, one under the oldest key and one whose master key is not in the collection. |
| `C/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/` | A vault policy, a web credential with its schema file and a credential of a made-up schema whose secret is in attribute 100. |
| `C/Users/sample/AppData/Local/*/User Data/Local State` | Chrome (DPAPI key and an app-bound key of flag 1, AES-GCM), Edge (DPAPI key and a plain app-bound key), Brave (DPAPI key and flag 2, ChaCha20-Poly1305) and Chromium (flag 3, a key held by CNG, which Juntei doesn't read). The browser key is `40` to `5f`. |
| `C/Users/domainuser/`, `C/Users/legacyuser/` | Two domain accounts' master keys, each with a domain backup key section for the RSA key in `domain-backup-key.pvk`: `domainuser`'s opens with its NT hash in the PBKDF2 form of Windows 10 and later, `legacyuser`'s with the older NT hash form. `domainuser` has one credential. |
| `C/Windows/System32/config/SYSTEM`, `SECURITY` | Small hives that hold a made-up boot key, LSA key and `DPAPI_SYSTEM` (current and old value), and the computer name `HOST01`. |
| `C/Windows/System32/Microsoft/Protect/S-1-5-18/` | SYSTEM's machine keys (one under the current `DPAPI_SYSTEM`, one under the old one) and user key, each folder with its `Preferred` file. |
| `C/Windows/System32/config/systemprofile/` | A Task Scheduler credential under SYSTEM's user key. |
| `C/ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/` | Wi-Fi profiles: a WPA2 passphrase under the machine key, an exported profile with the passphrase in clear text and an enterprise profile without a key. |
| `B/Users/sample/` | A second computer's profile of the same name, with another SID (`S-1-5-21-1000000011-2000000012-3000000013-1001`), whose password went from `Vista-Pass-2008!` to `Sample-B-Pass-2026!`: a master key (in `Preferred`), a Windows Vista style HMAC-SHA-1 and 3DES key under the old password, a CREDHIST entry in the Windows Vista style (SHA-1 and 3DES, its hashes padded to 8 bytes), four Credential Manager files (a domain password `あいうえお` and a domain visible password `東山` in UTF-16LE, which are valid UTF-8 too, a generic token in UTF-8 that is valid UTF-16LE too, and a 3DES and SHA-1 blob under the old key) and a vault with one web credential (`東山`). |
| `damaged/` | A master key cut short, one whose HMAC does not match, one with 4,294,967,295 rounds, 64 zero bytes named like a master key, a `Preferred` file naming a missing key, a CREDHIST cut short, a credential cut short, one with a damaged signature, one with a damaged length, a vault policy and credential cut short, a Local State that is not JSON, one whose key lacks the `DPAPI` prefix, a Wi-Fi profile cut short and one whose key is not hexadecimal. |

## lab/

Files from a Windows 11 virtual machine, copied from a temporary local account `analyst` that was
made for these tests and deleted after. Its SID, `S-1-5-21-3356285856-4105970591-36318455-1002`,
holds the virtual machine's computer SID; nothing else in the files names the computer. The
account stored made-up credentials (`cmdkey` and `CredWrite`), two vault credentials
(`PasswordVault`) and opened Edge and Brave, then changed its password.

| Folder | What it holds |
| --- | --- |
| `before/Users/analyst/AppData/Roaming/Microsoft/Protect/` | Before the password change (password `Juntei-Sample-2026!`): the first master key, `Preferred` and an empty CREDHIST file. |
| `after/Users/analyst/AppData/` | After the change (password `Juntei-Sample-2027!`): the same key encrypted again, two newer keys (one in `Preferred`), CREDHIST with the old password's hashes, six credentials (one written after the change), the vault (`Web Credentials`) and Edge's and Brave's `Local State` files cut down to `os_crypt.encrypted_key`. A Microsoft account device credential that Windows made was left out. |

## Independent check

Impacket 0.13.1's `dpapi` module and `secretsdump` (a modified Apache License 1.1; run, not
copied) open the same master keys, CREDHIST entries, credentials, vault policies and credentials,
Wi-Fi keys, browser keys (with the AES-GCM and ChaCha20-Poly1305 steps done by hand) and
`DPAPI_SYSTEM` values: all 29 secrets of `synthetic/C` with the passwords and hashes above, the 3
opened with `domain-backup-key.pvk`, all 9 of `synthetic/B` and all of `lab/` with `analyst`'s
passwords agree with `parse-dpapi --reveal`. Impacket reads a CREDHIST entry's hashes as padded to
16 bytes, so for `synthetic/B` that one length was changed to the cipher's block (8 bytes for
3DES). Impacket keeps trailing NUL characters in text secrets, which
`parse-dpapi` removes.

SHA-256 of the files under `synthetic/`:

```
546c847b458ab2c39325f013f5dbeaf913e078538ae4bd37776d509f64c30f18  B/Users/sample/AppData/Local/Microsoft/Credentials/3BFFFA84113B999B296A26D15ED93917
a0f43f677d2713edf9465a4220b03a24252636d3f7ea2d5c101faf13be418bc7  B/Users/sample/AppData/Local/Microsoft/Credentials/7504A53D0751D8117D90C05765D711E8
1c82981d73e6f41a821e4f7e67af9b693db2f2e797f86ea5003c22a2ccaf140a  B/Users/sample/AppData/Local/Microsoft/Credentials/8312323E1EA39C0D573007171C215F06
2e5a35631bfe9c283983c655f306531c88fb655961a2200f0daeaf8940dcade7  B/Users/sample/AppData/Local/Microsoft/Credentials/D569C38659E4E7C2DEFAD83D798E2779
01609971cadfea1f5c8f97b8ef0a88a4934b96c1ee6bede109a12ae19bb526d7  B/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/3CCD5499-87A8-4B10-A215-608888DD3B55.vsch
2be851cb3a3687f45238265f03ef05a2db0fbe0cbba9116b7457e01c78008fc2  B/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/A3601D7485862FB5CD60365465761ED76CABEA33.vcrd
57d2ebdf24644e8c83cd921113098957fe35884b0094bd114e98db380fadf2ef  B/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/Policy.vpol
445c800221db77c4de3f0b4d8db45f0740eb0ae0c5aedc2fdccf2478c047b624  B/Users/sample/AppData/Roaming/Microsoft/Protect/CREDHIST
79fab5a8b4474d07e5f8bd9b664d1c50d8c163a4793a19be52f4097ddd9765ff  B/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000011-2000000012-3000000013-1001/0a95841c-dd3b-403c-9356-9e836d3e6097
216a1b2cc0186ab55a58c678589ba2938524cdfb88b58e074642838b1ff1e21f  B/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000011-2000000012-3000000013-1001/1246888a-fad1-4461-868b-3572c87c9ba1
673e22e822d4356d592350f1be2b1ebe8e6cf15e086826ed0ad213fe7a056aed  B/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000011-2000000012-3000000013-1001/Preferred
4e566fe45122fa3795730ea901ff43bb329cea4492103eb8e718a07dfd878d20  C/ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}/{0A000000-0000-4000-8000-000000000001}.xml
a4d928097632a51144f15931193068f3c4a3aaac5314b788e23fdfa0c4eb6646  C/ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}/{0A000000-0000-4000-8000-000000000002}.xml
846358889820f16ef05965a0368e85020af9c7e78c66fb71ab0e4545792becbc  C/ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}/{0A000000-0000-4000-8000-000000000003}.xml
d1553cc99e11d83cc09519a69a21c2d086769e554b91d29aad2ac3c1603d0464  C/Users/domainuser/AppData/Local/Microsoft/Credentials/919707D8D1354FAE93A499CB29BBEF2C
bf6ce28f4d3db945de2cedef23543a9a28ac85cf9c0c02545108f5eacf45901d  C/Users/domainuser/AppData/Roaming/Microsoft/Protect/S-1-5-21-3000000004-2000000005-1000000006-1105/7bc6a613-9e1c-4bad-983c-2a38b7aa48f6
ee43f955822678880614cbc07aee23c2fe214c625ffbfcab3124b12fb7c2976b  C/Users/domainuser/AppData/Roaming/Microsoft/Protect/S-1-5-21-3000000004-2000000005-1000000006-1105/Preferred
39d9cfae92b59eb0a542ce7a58881375fae69840c841a82e54b3e62a31591191  C/Users/legacyuser/AppData/Roaming/Microsoft/Protect/S-1-5-21-3000000004-2000000005-1000000006-1106/9204efab-c5ec-490a-a3b7-4065b5682876
003fe1e4d158729841123b421b804dd8ffaeeee56589807e52ae57718f5ed6e8  C/Users/sample/AppData/Local/BraveSoftware/Brave-Browser/User Data/Local State
51f9ec89f25add7edc96cfcd9b550142d03d315b05f5c6ddf1fefe3e1a95708d  C/Users/sample/AppData/Local/Chromium/User Data/Local State
3ed0bbd6b8f812b97caf04eeb06563d8001e6b7baed43144a7b16f32fedcab26  C/Users/sample/AppData/Local/Google/Chrome/User Data/Local State
c35ec7493652886b8a42a67900f82c7dd9e903ef1abeedb1305a312049e6f173  C/Users/sample/AppData/Local/Microsoft/Credentials/1A231EFDC87349CF3B68D1EBF82FE2F6
fe73b7fac7e20de1660043486a474c59aa07b5f73e9786d9309ad6242df73eb7  C/Users/sample/AppData/Local/Microsoft/Credentials/29244AAB781F62DF9D3A642FB4E62FEA
82b1d452912d9088be5a83ecec43d8a20d2b9a35981dda62b33fdece3cdfb3ac  C/Users/sample/AppData/Local/Microsoft/Credentials/68E7F7DE3A9957AD00EEDFCC883A3185
400c26cb295f6316134c824f0389908165684fe21a758c280b68c8be7d3a12ba  C/Users/sample/AppData/Local/Microsoft/Credentials/BF3AFCD9DD527B05E020BE2AE988B484
f10e892d8eb5f58f60fcc2f1cedd3d5b11874cecf118d2d664c1f8cd68839182  C/Users/sample/AppData/Local/Microsoft/Credentials/C725C1B4230CA79BC147242D9563A7FF
8b019f112a5e087b2d6b6714c46e711aad3ec0f4128e8ec4803739c1778a19fa  C/Users/sample/AppData/Local/Microsoft/Edge/User Data/Local State
81b2a5c04eb6d800d441a5ba464a3497719bbe32613d9644a5fadeea601df723  C/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/33682F3336F75C82FDE96F7531943338CF7D2E35.vcrd
01609971cadfea1f5c8f97b8ef0a88a4934b96c1ee6bede109a12ae19bb526d7  C/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/3CCD5499-87A8-4B10-A215-608888DD3B55.vsch
b206c95d3b415cf8409fe1f3d925990dc1476c919786a36f1185e6f0ec94eac8  C/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/575E6A95867CD2BF71A68692BA3F0318BC48899A.vcrd
b77e34e719b6615483fd0c9b7cf153f25dedfcf5cfa60117c86904504643f812  C/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/Policy.vpol
3df480c7c4e3d7f14bc0d378db2c6b27edd52a5f1070811eb0e590b2e8e82c30  C/Users/sample/AppData/Roaming/Microsoft/Credentials/1EDC0A12B4F6727504B08C27248696B1
6042799b3b26b43b1b039b82f695cbc463283acd88182c1ba8dd2e39476f5697  C/Users/sample/AppData/Roaming/Microsoft/Credentials/B58BB1B4DC491ECCB6561D72441C1200
535d61fd73573f9b3135e07d2bc063c08a252e1377c96c6af607ca41ab8d9f95  C/Users/sample/AppData/Roaming/Microsoft/Credentials/F28FB2761B60651AA44C838D018D3480
9516f1fd7aae4e775eb32b759136d5843aa90c5068e39251c0a7fff889b5e019  C/Users/sample/AppData/Roaming/Microsoft/Protect/CREDHIST
aedc403bdf06e6f611418b24ba9b8fd87af64c615bd356a4fa621cd04955a0cb  C/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/0102614f-aff1-414c-a34b-2b4bcf30225e
483442a73f05356c712f2114948c12bb487fe9e7ebe4120f20d9d5e3d7006024  C/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/5eab4563-6111-4166-97c0-646438fe86f7
405be25702725e26a58fb8f12f381b8b64030b943371baf74fef93db976fdc33  C/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/6b1e0cce-34ed-42e2-8b0f-477cf8150c6f
fd877822bbdfb059b9de385aa6abc5061716008bed3df68544596baa33331b88  C/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/Preferred
483f6d09dda83fce01aa6d7bc09a6307eb6e6632ec89f87552b3a8cd9221d852  C/Windows/System32/Microsoft/Protect/S-1-5-18/38744a8e-134c-427f-9768-521ebcfdffad
5211b8a8b8cdc5efdfbca59c0aeb1cd83552feb5d1bbafb3d8ea9c75285e6404  C/Windows/System32/Microsoft/Protect/S-1-5-18/44065613-11ab-4902-afdc-68033b8a6efd
c230bc1443cb8cafd73bb468c27be56e6957b1ab54133776043d6feec61ed238  C/Windows/System32/Microsoft/Protect/S-1-5-18/Preferred
e50301b6cfaf6cffbdaa58bb5ede8a2cc93572cf886de3a0b91144362942f363  C/Windows/System32/Microsoft/Protect/S-1-5-18/User/2a101e90-1474-4316-bc3a-3cd4c15022ea
0d50890ba19361b801371e6411bd76cb3069294e6773330051bcb43e8ee3b751  C/Windows/System32/Microsoft/Protect/S-1-5-18/User/Preferred
1e76a98e77880ba698b3c3d797474b2b38447fc34aae8d4fdaa8a3313316206e  C/Windows/System32/config/SECURITY
50014012f417833d0fd59b1bf32eff20dc9a4e690b5cc7fec5ab14dd9a5d07a4  C/Windows/System32/config/SYSTEM
b1c13961bbcf45b6f6402b1b8e644d76de1c771b61e82af1b99ee2ec2e876f1a  C/Windows/System32/config/systemprofile/AppData/Local/Microsoft/Credentials/7E93AB30A3964B2D8381465B4DC8D653
350f684f3a7f9b1281e19a4a009cecaf0b48c311e6d6ecbbc388811eb1db9533  damaged/ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}/{0D000000-0000-4000-8000-000000000001}.xml
15e6b9b96ec879bc403172aba9e653b3a8eef4d24507331cd51483e9f4185664  damaged/ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}/{0D000000-0000-4000-8000-000000000002}.xml
3b6ec0239f4ab836f9cbf9726917912161153d1647f8934b31f3c5865c887044  damaged/Users/sample/AppData/Local/Google/Chrome/User Data/Local State
5c00292cea875b420bd28670bafafe61b9073507565503e86aac06d4e43a36b5  damaged/Users/sample/AppData/Local/Microsoft/Credentials/D0000000000000000000000000000001
81711df04c94e0862b75527f999b70667d4ef1a16bcb268285bb5b0daa77e3a7  damaged/Users/sample/AppData/Local/Microsoft/Credentials/D0000000000000000000000000000002
9b5a7adc4bb87958578a651781d7d03a7a9309cb9144cdaf260ca17a6c907769  damaged/Users/sample/AppData/Local/Microsoft/Credentials/D0000000000000000000000000000003
77877d4fec9eecd567ab663397de6e15d2ebbddec10bf28df221497fd05f6fbb  damaged/Users/sample/AppData/Local/Microsoft/Edge/User Data/Local State
b5f66a0c7ca9cd75c1bc063210bbfaf5da18b4906d2724b42f619ae4828aec40  damaged/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/CUT0000000000000000000000000000000000000.vcrd
103ad8e697d092533aa1f385d196bec42e2c581c74723b109fdd000a1be77134  damaged/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/Policy.vpol
34673811d5faf82b6437cf8c64912911e6c05463fbf95f15a0afedcb391ea239  damaged/Users/sample/AppData/Roaming/Microsoft/Protect/CREDHIST
0147b66db1156eefb6426f933a4fb6f3f4f1382e843f3a95f4679e86ca7c285e  damaged/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/02b72b81-95b9-4076-9a4e-32eef3ab6641
843fc197a8319d9cafb2b162e7cab2b2a6812cbc7a1ac7851171b2ba8de4ea6e  damaged/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/0b873f8b-b1d8-4d51-9d15-e2c84d1d9b05
f5a5fd42d16a20302798ef6ed309979b43003d2320d9f0e8ea9831a92759fb4b  damaged/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/5dab1a8f-5c0e-4685-99b3-3c80debab49e
405be25702725e26a58fb8f12f381b8b64030b943371baf74fef93db976fdc33  damaged/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/6b1e0cce-34ed-42e2-8b0f-477cf8150c6f
31af7ec9e89bf3ff7337b5d1b05a127bfe14e214948c86c40c3bda8fb98c0f60  damaged/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/Preferred
f95d3ec6e85fe17d52197e3c3088d4886ea461f917c9c90e32da8b5e6a980549  damaged/Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-21-1000000001-2000000002-3000000003-1001/a979fb20-8b07-4c0d-ad3b-1c0f4ddcd089
1e90cb693b5bc09a2829485dd41d962d6cb98327afc17d28b24e7cef33fd3667  domain-backup-key.pvk
dde9f2ed9c91fde11f2a9b8f54f56b313c247e8bed76d548711ed7d4f551f668  keys.json
```

SHA-256 of the files under `lab/`:

```
fe2ab5f222f483bb40676201450585ce42b82b85f60df3c5d8b5e9374de733b9  after/Users/analyst/AppData/Local/BraveSoftware/Brave-Browser/User Data/Local State
dbbe4ebe4b2b9ff8efa5d5e37148370e00f18cb406b4a2b29b4c0118d5b154b9  after/Users/analyst/AppData/Local/Microsoft/Credentials/CADC9F78C32D2A25F904A035D0CE6082
c1e03c1976a12dc415e4d87617e9060010143dce2fe09659228d79903593ecd7  after/Users/analyst/AppData/Local/Microsoft/Credentials/E040E0B01D23AD8F8695FF35FE7003F8
8b589f38b3a50175cff190d3531c3d25e1f8835ffc20e36014fdb9fa413d2ee2  after/Users/analyst/AppData/Local/Microsoft/Edge/User Data/Local State
f942dc0799aed7f3e81561d792fae85683e28a3b62e22d745bf770d721dcf431  after/Users/analyst/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/0D3A87D84F3BA82247F3F59ECDC82151DE5BA5B1.vcrd
ca469f2580e20b3d1077355a1e0e673be724ac15ab15e859b7bc3bcf60854120  after/Users/analyst/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/3CCD5499-87A8-4B10-A215-608888DD3B55.vsch
0dbc5f8541b16ca77333ee5a68e9227500bc12c1c222e6c46f55067c4c2e74e2  after/Users/analyst/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/6B60C33BD00DE99AD2D0FB20856972440F478214.vcrd
4af7b1e6b352881629bf9957661f580795a455a1f8edcaa2748443582cc4e9f4  after/Users/analyst/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/Policy.vpol
c8b5606b8ee6dd0fba5dc06edb105ff2d3af9c1db5aa73f6bc66f606e0326bc1  after/Users/analyst/AppData/Roaming/Microsoft/Credentials/098CA7103DBEA01E853A13AB5D55C78B
28fbe7475d1691209fb0f5b50553a8287a7fc3ca5640cf58aac28827d1e4046d  after/Users/analyst/AppData/Roaming/Microsoft/Credentials/7C2DF0A9C2D4464F13EF4875B528D2D9
425dfd9c971044f31abbe00c283c6754f886407d8b0ffa1552ebda1a3157acff  after/Users/analyst/AppData/Roaming/Microsoft/Credentials/C5C06453E4AF4C75CB4FFBDD9417C7D6
41dd7a3d80b5aa8186229a00e5accb943739c6f0821aa02020deb182463d3a73  after/Users/analyst/AppData/Roaming/Microsoft/Credentials/D1E3D5CDBDD5C02D9A9964FA8FE3DE91
7d42174bfed325a4df793b402c2b73df9fe7b8be07912c9df42a161b1819d38a  after/Users/analyst/AppData/Roaming/Microsoft/Protect/CREDHIST
9b79ddf2d83993df124b2104520b89e0860a132dd2588a9274aed6e2cc6e5b26  after/Users/analyst/AppData/Roaming/Microsoft/Protect/S-1-5-21-3356285856-4105970591-36318455-1002/1bca1312-ce99-4f25-98c0-112e21e01a44
e4931276af2a11535940decbcb1bd2e8858367702367dd3b5a62ab6a459db70e  after/Users/analyst/AppData/Roaming/Microsoft/Protect/S-1-5-21-3356285856-4105970591-36318455-1002/992d432a-b92a-4d07-a632-2dc261e86f7d
794f0c238c9103b05e44fe2d7b2aaece8640105320e1f40beb50d4d3d1a7028e  after/Users/analyst/AppData/Roaming/Microsoft/Protect/S-1-5-21-3356285856-4105970591-36318455-1002/9b8a7df3-3ce0-42f8-bd60-989579202463
daa3f26537f52845a43df69f444cf5d1a33faaf72e813103e0d91af6a7550616  after/Users/analyst/AppData/Roaming/Microsoft/Protect/S-1-5-21-3356285856-4105970591-36318455-1002/Preferred
c545243f69611848a439de6211b312d7c2490923394a5978956618e69161f22e  before/Users/analyst/AppData/Roaming/Microsoft/Protect/CREDHIST
18636bd004e17215c5e91e14e86e56c65a7877284a6743c13000c984e4b5a40a  before/Users/analyst/AppData/Roaming/Microsoft/Protect/S-1-5-21-3356285856-4105970591-36318455-1002/992d432a-b92a-4d07-a632-2dc261e86f7d
8db72e1700f3904bc687f4419ccc850b7d052f7aaaf86a1ec247bd0efb8e1870  before/Users/analyst/AppData/Roaming/Microsoft/Protect/S-1-5-21-3356285856-4105970591-36318455-1002/Preferred
```
