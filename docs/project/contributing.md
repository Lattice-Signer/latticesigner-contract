# Contributing

Each repository has a `CONTRIBUTING.md`; the short version:

1. Pick an issue labelled `Stellar Wave` and ask to be assigned.
2. Work on a branch, run the checks in [Setup](../developer/setup.md), and add tests for any behaviour
   change.
3. Change the test vectors only with `UPDATE_VECTORS=1`, and copy them to the SDK in the same pull request.
4. Open a pull request that says `Closes #<issue>` and update `CHANGELOG.md`.

Never commit keys. Testnet and local networks only.
