# CryptnetUrlCache test files

No public collection has CryptnetUrlCache files, so these are synthetic. `make_synthetic.py`
writes them (`python3 make_synthetic.py`; the same bytes on every run) in the layout Windows uses.
Each MetaData file has a 116-byte header, then the URL and the ETag in UTF-16LE. Its name is the
upper-case MD5 of the URL, and an OCSP response's name is `<hash>_<MD5>`. Every value is invented: the
servers are documentation names and addresses (`example.com`, `example.net`, `example.org`,
`198.51.100.0/24`) apart from Windows Update's trust list URLs, and the executable is only an `MZ`
header with text, not a program.

| Folder | What it holds |
| --- | --- |
| `synthetic/C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/` | Two downloads of the kind `certutil -urlcache -f` leaves (an `MZ` file with an ETag and a proxy ID, and a PowerShell script), a code signing CA certificate, an OCSP response with pre-fetch error 50, a ZIP whose Content file is missing and a Content file without its MetaData file. |
| `synthetic/C/Users/alice/AppData/Local/Packages/Microsoft.WindowsStore_8wekyb3d8bbwe/AC/Microsoft/CryptnetUrlCache/` | An app container's cache: one OCSP response. |
| `synthetic/C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache/` | SYSTEM's cache: a validated CRL with an ETag and max-age (pre-fetch status "OCSP offline"), an empty disallowed certificate trust list placeholder and a pin rules CAB, both with flushing disabled. |
| `synthetic/C/Windows/ServiceProfiles/NetworkService/AppData/LocalLow/Microsoft/CryptnetUrlCache/` | NetworkService's cache: one OCSP response whose pre-fetch is pending. |
| `synthetic/damaged/CryptnetUrlCache/` | A MetaData file cut inside its header, one whose URL size runs past the end, one with a pre-fetch structure of another size and one whose name is not the MD5 of its URL and whose Content file is shorter than its MetaData says. |

## Independent reading

AbdulRhman Alfaifi's [CryptnetUrlCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
(MIT) reads the 10 MetaData files under `synthetic/C/` with the same URL, last sync time
(its LastDownloadTime), Last-Modified time, content size, ETag (it removes the quotes) and Content
MD5. The only difference is the ZIP with no Content file: it writes 32 zeros as the MD5 and
`parse-file cryptnet-url-cache` leaves the MD5 empty. It does not read the damaged files (Python's
`struct.unpack` fails on the short header). The other fields follow Microsoft's
`CRYPTNET_URL_CACHE_PRE_FETCH_INFO`, `CRYPTNET_URL_CACHE_FLUSH_INFO` and
`CRYPTNET_URL_CACHE_RESPONSE_INFO` structures in `wincrypt.h`.

SHA-256 of the files under `synthetic/`:

```
a422911d1b55746ef099d943d8eb40332d8c146b3e2967e5f8bcd379b11a21c6  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/0F1E2D3C4B5A69788796A5B4C3D2E1F0
c1648c4e657b95294304af604b4c1771aa3536fb6789312eccdfb312ab7f9530  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/10E437129DEAE97B03A6755EFCE04291
acd8f68a0b74f4094893c8735e008e0e94095e89c1217f5adab0fb3540f6d3f4  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/1F2E3D4C5B6A79880102030405060708_2E49C6F797DCDB099C8CE20FD63FF012
9d02a383c4c13345a5a7572c98672df124e9c85ad53ff021a5a3e72d8ef79df9  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/42144B09D3FB4C625C8B9515846C4CD0
45ad10d6c85707c2a36742a2f0776f88110bb735a108faf94a29ef19cf96c16d  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/47B5595AD7A86A28728952677324FF0D
2c8551ff0597762e63dc66297d4e2d9523ff7b32855b5ca70d282cfe8923b6db  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/10E437129DEAE97B03A6755EFCE04291
f390e6a92aa64ebb1b69b88cfda3d2aed9aa3c4e7bddc67c559cc4aa6c87fd5b  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/1F2E3D4C5B6A79880102030405060708_2E49C6F797DCDB099C8CE20FD63FF012
c7d20cacfc569e1fa78e5d48610a5e879788d8b869fe15db1087234b633b2d64  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
0c092e054ea5c3da0a20a911653adcce4fa678f394df0f8e4608274f61804dc1  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/47B5595AD7A86A28728952677324FF0D
9d0b39acc292c9fd47de1a770e0aa2acaf8ffa8ef88874b7ddeed2257b13bb74  C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/50A5FD4E25B9ED0D0734C2F140597E15
acd8f68a0b74f4094893c8735e008e0e94095e89c1217f5adab0fb3540f6d3f4  C/Users/alice/AppData/Local/Packages/Microsoft.WindowsStore_8wekyb3d8bbwe/AC/Microsoft/CryptnetUrlCache/Content/A0B1C2D3E4F5061728394A5B6C7D8E9F_4DDA434095FF78F49DDDDD18307CFDF1
010c1150131bc67002180c33e38a49d5d72c3943c536a8b9548ab29da4ad7c26  C/Users/alice/AppData/Local/Packages/Microsoft.WindowsStore_8wekyb3d8bbwe/AC/Microsoft/CryptnetUrlCache/MetaData/A0B1C2D3E4F5061728394A5B6C7D8E9F_4DDA434095FF78F49DDDDD18307CFDF1
acd8f68a0b74f4094893c8735e008e0e94095e89c1217f5adab0fb3540f6d3f4  C/Windows/ServiceProfiles/NetworkService/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/9C8B7A6F5E4D3C2B1A09F8E7D6C5B4A3_2623A1326D6F2D1A3052BE3D844F218B
b781381a97093bf13f2ea8bb18af8911e7cc4fc7cf8476497cf2e14c37a7a6cb  C/Windows/ServiceProfiles/NetworkService/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/9C8B7A6F5E4D3C2B1A09F8E7D6C5B4A3_2623A1326D6F2D1A3052BE3D844F218B
048135452d577d6bc082c386f269e483fc65ae507643074839b0bb9db72a67bd  C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/BABFB376B64A9B56D63D53EC95C1690A
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/BEC1EA2FE4F3B4AC3DFB4DE339C2FF73
87257a74e13e74d25e34b63621c00ecaec020082741706ea6065947eb6d411fc  C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content/E4A2670927842A6B0D1F3519C4C1F849
8ec9bdd10908e953ebab8d8e6bc864b40934e03052350b38ea98e6c5f8e24b54  C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/BABFB376B64A9B56D63D53EC95C1690A
065358c5adf353555ade715cd1956028fbfe148e549ca1084ac464b7f7cb4f76  C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/BEC1EA2FE4F3B4AC3DFB4DE339C2FF73
a0299ea789db5f81f6c8a6a704a580683622fe6c37e826109825322e59f0b452  C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/E4A2670927842A6B0D1F3519C4C1F849
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  damaged/CryptnetUrlCache/Content/B2135A95F9E93FA402DCC70F0C675681
9d02a383c4c13345a5a7572c98672df124e9c85ad53ff021a5a3e72d8ef79df9  damaged/CryptnetUrlCache/Content/FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF
67d6d47b3cc6ec7fe836fec9b843a79b563e0dd35efee3f38d55c84c05fba6df  damaged/CryptnetUrlCache/MetaData/0123456789ABCDEF0123456789ABCDEF
902b86a0567c8ffa588f5706b48517678d095cd699881218cbfdc882b2a59871  damaged/CryptnetUrlCache/MetaData/9AA19FF4DF7049C57E4B96248877E6CF
cced7a8da7c2f81816aa53c5ab9be2c7184b9cca060b076a85455b76762bc1a8  damaged/CryptnetUrlCache/MetaData/B2135A95F9E93FA402DCC70F0C675681
dd9c220f8708bfee4f7570f76c35764b55a9ce27ab00fe51794eb93d8e4284ca  damaged/CryptnetUrlCache/MetaData/FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF
```
