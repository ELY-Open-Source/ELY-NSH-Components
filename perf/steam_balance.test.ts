import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2280 SteamBalance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2280" } });
  await measure(app, "2280 SteamBalance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2280 STEAMBALANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
