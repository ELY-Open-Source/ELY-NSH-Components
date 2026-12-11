import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1894 LinkInBio: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1894" } });
  await measure(app, "1894 LinkInBio mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1894 LINKINBIO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
