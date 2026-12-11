import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0177 TableOfContents: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0177" } });
  await measure(app, "0177 TableOfContents mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0177 TABLEOFCONTENTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
