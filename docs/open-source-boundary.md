# Open source and content boundary

Mochi's entire desktop pet foundation is open source: cross-platform host,
character animation/editing pipeline, outfit and custom character loader,
format, local controls, and official basic examples. The user can create and
install their own content without paying for the capability.

The official MOD storefront is the planned distribution and business layer.
It can sell creator or official higher-quality character, costume, animation
and expression packs while permitting free, locally authored packs.
The packages' own licences determine buyers' rights to their art; releasing
the engine as MIT does not grant rights to all commercial or third-party art.
The store's code and public content format can be open; never publish keys,
user records, paid artwork without rights, or payment/settlement secrets.
The store is not implemented by this prototype and no sale or payment is made.

Pair social interactions, social services, and actual game mechanics remain
in a separate private product repository, as requested. This public repository
must not include their implementations, operational data or private credentials.

The current 2D prototype uses OpenBone's MIT core, runtime and Canvas2D renderer,
without importing its scripting host or requiring third-party scripts.
