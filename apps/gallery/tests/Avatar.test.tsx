import { describe, open, test } from "nsh/test";

describe("Avatar", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Avatar" } } });
    await app.waitFor("role:image[Mara Linden]");
  });

  test("with no picture it shows the initials in mono", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Avatar" } } });
    await app.waitFor("text:ML");
  });
});
