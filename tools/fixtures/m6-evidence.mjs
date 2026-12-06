import { readFileSync } from "node:fs";

export function readM6Evidence(suffix = "") {
  const prefix = process.env.REVIA_M6_ERROR_FIXTURE;
  const setup = "先按 docs/agents/local-validation.md 的 M6 步骤运行 Rust 测试生成夹具。";
  if (!prefix) throw new Error("未设置 REVIA_M6_ERROR_FIXTURE。" + setup);
  try {
    return JSON.parse(readFileSync(prefix + suffix, "utf8"));
  } catch (error) {
    if (error.code === "ENOENT") throw new Error(`缺少 M6 夹具 ${prefix}${suffix}。${setup}`, { cause: error });
    throw error;
  }
}
