import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1348 TunerDisplay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1348" } });
  await measure(app, "1348 TunerDisplay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1348 TUNERDISPLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
