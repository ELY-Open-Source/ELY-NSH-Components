import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1646 ChargerOnRoute: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1646" } });
  await measure(app, "1646 ChargerOnRoute mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1646 CHARGERONROUTE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
