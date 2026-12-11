import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0876 LabResultTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0876" } });
  await measure(app, "0876 LabResultTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0876 LABRESULTTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
