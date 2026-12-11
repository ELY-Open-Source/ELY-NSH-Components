import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2581 DataSourceSync: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2581" } });
  await measure(app, "2581 DataSourceSync mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2581 DATASOURCESYNC");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
