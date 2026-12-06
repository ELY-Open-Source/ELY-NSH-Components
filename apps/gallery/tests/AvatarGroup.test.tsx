import { describe, open, test } from "nsh/test";

describe("AvatarGroup", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AvatarGroup" } } });
    await app.waitFor("text:ML");
  });

  test("people past the limit read as a count", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AvatarGroup" } } });
    await app.waitFor("text:+2");
  });

  test("screen readers hear everyone, including those folded into the count", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AvatarGroup" } } });
    await app.waitFor("label:Session collaborators: Mara Linden, Tomas Reyes, Ines Okafor, Jonas Weber, Priya Nair, Sam Hale");
  });
});
