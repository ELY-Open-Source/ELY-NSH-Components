import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2397 DrillingProgress: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2397" } });
  await measure(app, "2397 DrillingProgress mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2397 DRILLINGPROGRESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
