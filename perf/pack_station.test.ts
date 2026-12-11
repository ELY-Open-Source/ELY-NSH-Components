import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0730 PackStation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0730" } });
  await measure(app, "0730 PackStation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0730 PACKSTATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
