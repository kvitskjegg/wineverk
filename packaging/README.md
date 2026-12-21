# RPM sources

This checkout includes the XDG application ID fix in src/main.rs. Use the
spec from this checkout without the older OBS patch.

From the repository root, after committing the source files, run

```sh
git archive --format=tar.gz --prefix=wineverk/ -o packaging/wineverk-0.1.0-beta.3.tar.gz HEAD
bash packaging/prepare-vendor.sh
```

Upload the spec, the three generated archives and your OBS changes file
to a package working copy. Fedora 44 uses the compatibility lock and extra
crates. The other targets use Cargo.lock. Keep generated archives out of Git.
