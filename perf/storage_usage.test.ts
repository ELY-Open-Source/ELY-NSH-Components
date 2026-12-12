import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1438 StorageUsage: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1438" } });
  await measure(app, "1438 StorageUsage theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
