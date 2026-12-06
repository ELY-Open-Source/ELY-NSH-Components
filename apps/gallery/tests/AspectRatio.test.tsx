import { describe, open, test } from "nsh/test";

describe("AspectRatio", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AspectRatio" } } });
    await app.waitFor("role:image[Halftone knob print in a 16:9 frame]");
  });
});
