import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0401 AllocationDonut: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0401" } });
  await measure(app, "0401 AllocationDonut mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0401 ALLOCATIONDONUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
