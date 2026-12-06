import { describe, open, test } from "nsh/test";

describe("Icon", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Icon" } } });
    await app.waitFor("role:image[Record]");
  });
});
