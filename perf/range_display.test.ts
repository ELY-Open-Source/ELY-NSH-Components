import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1618 RangeDisplay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1618" } });
  await measure(app, "1618 RangeDisplay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1618 RANGEDISPLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
