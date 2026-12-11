import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2269 GasDetection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2269" } });
  await measure(app, "2269 GasDetection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2269 GASDETECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
