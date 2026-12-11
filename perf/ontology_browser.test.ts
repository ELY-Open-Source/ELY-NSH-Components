import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2579 OntologyBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2579" } });
  await measure(app, "2579 OntologyBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2579 ONTOLOGYBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
