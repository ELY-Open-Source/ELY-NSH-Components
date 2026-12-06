import { describe, open, test } from "nsh/test";

describe("Image", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Image" } } });
    await app.waitFor("role:image[Halftone print of a rotary knob from above]");
  });
});
