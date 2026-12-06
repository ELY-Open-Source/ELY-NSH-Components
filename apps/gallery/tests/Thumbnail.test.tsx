import { describe, open, test } from "nsh/test";

describe("Thumbnail", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Thumbnail" } } });
    await app.waitFor("role:image[Cropped halftone knob print]");
  });
});
