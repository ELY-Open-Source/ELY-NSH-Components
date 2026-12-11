import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2319 InverterStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2319" } });
  await measure(app, "2319 InverterStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2319 INVERTERSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
