import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1696 ChargerDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1696" } });
  await measure(app, "1696 ChargerDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1696 CHARGERDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
