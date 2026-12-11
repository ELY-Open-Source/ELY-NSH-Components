import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1298 MasterBus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1298" } });
  await measure(app, "1298 MasterBus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1298 MASTERBUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
