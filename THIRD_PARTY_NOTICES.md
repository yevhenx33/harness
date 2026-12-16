# Third-party notices

## Cloudflare Skills

Cloudflare and the contributors to [cloudflare/skills](https://github.com/cloudflare/skills)
publish the following packages under the [Apache License, Version 2.0](LICENSE).
Keep that license with copies of these packages distributed separately.

| Harness directory | Matching upstream directory |
| --- | --- |
| [agents-sdk](skills/agents-sdk/) | [agents-sdk][agents] |
| [cloudflare-email-service](skills/cloudflare-email-service/) | [cloudflare-email-service][email] |
| [cloudflare-one](skills/cloudflare-one/) | [cloudflare-one][one] |
| [cloudflare-one-migrations](skills/cloudflare-one-migrations/) | [cloudflare-one-migrations][migrations] |
| [durable-objects](skills/durable-objects/) | [durable-objects][durable] |
| [sandbox-sdk](skills/sandbox-sdk/) | [sandbox-sdk][sandbox] |
| [turnstile-spin](skills/turnstile-spin/) | [turnstile-spin][spin] |
| [web-perf](skills/web-perf/) | [web-perf][perf] |
| [workers-best-practices](skills/workers-best-practices/) | [workers-best-practices][workers] |
| [wrangler](skills/wrangler/) | [wrangler][wrangler] |

All ten package trees at [Harness ac2cafd][harness] match
[Cloudflare revision 30553f8][upstream] exactly, including all 53 files and
their Git modes. This identifies a matching public revision. The original
download revision remains unverified. That upstream revision has a
[single repository license][license] and no separate NOTICE file.

In this snapshot, the `turnstile-spin` README’s link to step 11 is broken. Use [step 11, “Persist skill”](https://github.com/cloudflare/skills/blob/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/turnstile-spin/SKILL.md#L125).

See [Harness provenance](docs/provenance.md) for the maintainer’s statement and its scope.

[harness]: https://github.com/yevhenx33/harness/tree/ac2cafdeb6fe7f794af3b72fbdc7301531ccb8e0/skills
[upstream]: https://github.com/cloudflare/skills/commit/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a
[license]: https://github.com/cloudflare/skills/blob/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/LICENSE
[agents]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/agents-sdk
[email]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/cloudflare-email-service
[one]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/cloudflare-one
[migrations]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/cloudflare-one-migrations
[durable]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/durable-objects
[sandbox]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/sandbox-sdk
[spin]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/turnstile-spin
[perf]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/web-perf
[workers]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/workers-best-practices
[wrangler]: https://github.com/cloudflare/skills/tree/30553f89ae1ef1e3c2917cd09d72dac992bb4e9a/skills/wrangler
