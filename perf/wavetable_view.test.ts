import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1317 WavetableView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1317" } });
  await measure(app, "1317 WavetableView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1317 WAVETABLEVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
