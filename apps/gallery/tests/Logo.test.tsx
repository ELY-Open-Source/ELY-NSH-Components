import { describe, open, test } from "nsh/test";

describe("Logo", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Logo" } } });
    await app.waitFor("role:image[Halden Audio]");
  });
});
