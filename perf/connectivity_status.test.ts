import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1727 ConnectivityStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1727" } });
  await measure(app, "1727 ConnectivityStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1727 CONNECTIVITYSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
