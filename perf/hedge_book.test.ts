import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2366 HedgeBook: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2366" } });
  await measure(app, "2366 HedgeBook mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2366 HEDGEBOOK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
