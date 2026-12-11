import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0238 ImageCompare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0238" } });
  await measure(app, "0238 ImageCompare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0238 IMAGECOMPARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
