import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1298 MasterBus: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1298" } });
  await measure(app, "1298 MasterBus theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
