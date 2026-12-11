import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2494 EvidenceLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2494" } });
  await measure(app, "2494 EvidenceLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2494 EVIDENCELOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
