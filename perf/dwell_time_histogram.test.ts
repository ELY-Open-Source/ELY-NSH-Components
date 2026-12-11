import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0815 DwellTimeHistogram: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0815" } });
  await measure(app, "0815 DwellTimeHistogram mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0815 DWELLTIMEHISTOGRAM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
