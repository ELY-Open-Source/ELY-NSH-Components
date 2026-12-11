import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1719 OtaUpdate: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1719" } });
  await measure(app, "1719 OtaUpdate mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1719 OTAUPDATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
