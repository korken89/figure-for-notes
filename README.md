# Figure for Notes

Helper for managing assets (drawings/block diagrams) between tablet and PC notes.

1. Save files to `inbox` on tablet, synced via favorite tool (e.g. `syncthing`)
2. This app will move the latest version to `assets` and delete the inbox file
3. Print out the Markdown image embed for use in the editor

E.g ` <cmd> <my-image>` will look for the latest image `<discarded-name>.{jpg, png, svg}`
in the directory defined by `FIG_INBOX`, move and overwrite it in the directory
of the local path `assets/<my-image>`, and delete it in the original location.

After this it will print the `![](<path_to_image_in_assets>)`.

This means that the inbox is global, and assets are local.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
