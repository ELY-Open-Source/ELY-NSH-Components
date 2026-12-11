import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1430 IngestCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1430" } });
  await measure(app, "1430 IngestCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1430 INGESTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
