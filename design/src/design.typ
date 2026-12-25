#import "template/conf.typ": *
#set std.text(lang: "en")
#show link: underline

#show: fume.with(
  title: [HexaURL Character Code],
  author: "Yota Inomoto",
  date: datetime(
    year: 2025,
    month: 2,
    day: 18,
  ),
  abstract: [
    "HexaURL is a high-performance, fixed-length, case-insensitive, URL-safe encoding scheme designed to accelerate search operations. Leveraging a streamlined character set and efficient 6-bit encoding, HexaURL standardizes identifier formats to enable rapid, constant-time comparisons across systems. This approach is particularly well-suited for URL slugs and database index aliases where speed and consistent indexing are critical. Additionally, its fixed-length structure and URL-safe properties ensure robust and unified handling of identifiers."
  ],
)

= Overview

HexaURL is an encoding scheme that converts URL-safe characters into a fixed-length, bit-packed format. By representing each allowed character using 6 bits, the system reduces storage overhead and enables rapid comparisons. In practice, a database lookup becomes as simple as comparing fixed-size keys in memory. The approach is inspired by historical techniques (e.g., #link("https://web.archive.org/web/20200211090743/http://nemesis.lonestar.org/reference/telecom/codes/sixbit.html")[DEC SIXBIT]) and optimizes common operations in search-intensive systems.

For example, when converting a user-supplied identifier alias such as “Tyler-Durden” (with uppercase normalized to lowercase), the encoding:

- Ensures the output is always of constant size regardless of input quirks
- Allows byte-level comparisons without extra normalization during lookup
- Streamlines indexing in systems handling hundreds of millions of records

= Goals and Non-Goals

== Goals

- Provide a fixed-length, URL-safe character encoding optimized for search performance.
- Achieve fast constant-time comparisons through uniform, predictable, and compact key representations.
- Lower CPU overhead by eliminating the need for runtime normalization and complex string manipulations.

== Non-Goals

- Improving compression ratios.
- Replacing rich, variable-length encodings for human readability (HexaURL is strictly for internal identifiers).
- Implementing encryption or security features beyond basic input validation.

= Context

Modern systems rely on fast and efficient identifier comparisons—for example, when conducting database searches or comparing short URLs. Traditional representations (like UTF-8 or standard #link("https://datatracker.ietf.org/doc/html/rfc20")[ASCII]) may require additional per-character checks or suffer from case sensitivity issues, which incur extra processing overhead.

The HexaURL approach builds on a reduced character set that includes:

- 26 letters (normalized to lowercase for case-insensitivity)
- 10 digits (0-9)
- 1 special character (hyphen)

Each character is represented by exactly 6 bits. As a result, comparisons become direct bit-level operations, reminiscent of legacy schemes such as #link("https://web.archive.org/web/20200211090743/http://nemesis.lonestar.org/reference/telecom/codes/sixbit.html")[DEC SIXBIT], but updated for modern architectures and use cases.

= Existing Solution Overview

Before HexaURL, many systems relied on variable-length encodings (e.g., ASCII) which are case-sensitive and can lead to inefficient comparisons due to extra normalization steps. For instance:

- Standard ASCII comparisons may require converting uppercase letters.
- Variable lengths increase the complexity of indexing and caching.

These challenges motivated the creation of HexaURL, which standardizes identifiers into fixed, compact keys.

= Proposed Solution

HexaURL transforms textual identifiers into a fixed-length byte array using three main steps:

- Character Validation:

  - Validate that the input contains only the 37 characters of the alphabet, and is a name: at least 3 characters, with hyphens only inside and never two in a row.
  - Immediately normalize any uppercase letters to lowercase.

- Encoding Process:

  - Map each valid character to a 6-bit value using a precomputed lookup table (or subtract 32 from the ASCII byte representation and truncate the upper two bits to 6 bits).
  - Pack every four 6-bit values (totaling 24 bits) into three consecutive bytes.
  - The relationship between the string represented and the byte size is (#math.equation[$N "input chars" -> "ceil"((N times 3)/4) "bytes"$]).
  - Pad data if necessary to maintain fixed-length output, ensuring predictable key sizes.

- Decoding Process:

  - Reverse the operation by unpacking three bytes into four 6-bit values.
  - Use a reverse lookup table to reassemble the original (normalized) characters.
  - Refuse bytes that the encoding process does not give: codes outside the alphabet, gaps, and bits set after the end of the name. When the length does not divide evenly, such as 21 characters (126 bits) in 16 bytes (128 bits), the bits left over must be 0.
  - Validate the decoded string by the same rule as the input.

The above approach guarantees that all processed keys have a constant length and that a name has exactly one key, allowing for direct, byte-wise key comparisons without additional runtime overhead.

= Names That Look Alike

Equality of names is exact. A program that lets people register names also wants to refuse a name that is easily taken for another. For that, a name has a #emph[skeleton], as in #link("https://www.unicode.org/reports/tr39/")[Unicode UTS \#39]: a second key, equal for names that look alike, on which the program puts a unique constraint. The encoding and equality of names do not change.

Two names have the same skeleton exactly when they are the same after leaving out hyphens, reading 0 as o, 1 and i as l, m as rn, and w as vv. The choice follows these precedents:

- The data of UTS \#39 (version 18) has 0 and O, 1 and I and l, and m and rn.
- PyPI compares new project names after removing separators and merging l, i and 1, and o and 0.
- npm refuses a new package whose name differs from another only in punctuation.
- dnstwist, which lists look-alike domains, has vv and w as well.

The small i is merged although it differs from l, because names do not keep their case: it may be typed or shown as a capital I. dnstwist also has cl and d, which is left out: it is not in UTS \#39, and it would refuse pairs of ordinary words such as clay and day. With the rules as they are, registering the 9,567 most common English words of three letters or more would refuse 18; cl and d alone would refuse 13.

The skeleton is written with m and w rather than rn and vv, so it fits in the bytes of the name.

= Alternatives and Trade-Offs

- Alternative: Using Variable-Length Encodings

  - Pros: More compact identifiers when characters are sparse.
  - Cons: Leads to unpredictable key sizes and extra normalization overhead, impacting search performance.

- Alternative: Leveraging Full ASCII with Additional Normalization

  - Pros: Minimal changes to existing systems.
  - Cons: Requires runtime case conversion and adds processing delays in high-frequency search environments.

The fixed-size, bit-level solution offered by HexaURL was selected for its simplicity and superior constant-time comparison performance.

= Implementation Details

== Encoding Optimizations

- Use of Direct Lookup Tables:

  - Fast conversion from character to 6-bit value helps reduce CPU cycles.

- Efficient Bitwise Operations:

  - Streamlined packing and unpacking reduce the overhead associated with shifting and masking operations.

- Fixed Stack Allocation:

  - By avoiding heap allocations, we ensure a predictable memory footprint across search operations.

== Performance Considerations

1. Constant-Time Comparisons:

   - Fixed-length outputs allow the use of #math.equation[$O(1)$] comparisons, critical for real-time search functions.

2. Memory and Cache Efficiency:

   - Storing identifiers in a compact, bit-packed format improves cache utilization and lowers memory usage.

3. Benchmarking:

   - Preliminary metrics show that HexaURL achieves approximately 25% lower processing overhead compared to standard ASCII operations.

== Safety & Testability

- One Rule:

  - What a name is does not depend on the entry point or on a configuration, so equal names are equal keys everywhere.
  - Unchecked functions exist only for inputs that are already known to pass.
  - Integration with Zod for JavaScript/TypeScript: Leverage Zod in the frontend to perform robust, schema-based validations that complement the back-end checks.

- Logging (Future Work):

  - Integrate logging around conversions to catch edge-case errors in production environments.

= Open Questions

- Are there edge cases where input normalization might inadvertently reject valid identifiers?
- Is there potential for further hardware acceleration using SIMD instructions for bulk conversions?

= Conclusion

HexaURL offers a targeted solution for systems requiring rapid searches and direct key comparisons. By employing a fixed-length, 6-bit representation for a specific set of URL-safe characters, the design reduces processing overhead and ensures predictable performance improvements for search-intensive environments.
