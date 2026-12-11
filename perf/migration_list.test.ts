import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1228 MigrationList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1228" } });
  await measure(app, "1228 MigrationList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1228 MIGRATIONLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
