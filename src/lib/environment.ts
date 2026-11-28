export type EnvironmentToolId =
  | "node"
  | "php"
  | "java"
  | "rustc"
  | "cargo"
  | "git"
  | "composer";

export type DetectionStatus =
  | "detected"
  | "notFound"
  | "ambiguous"
  | "inspectionError";

export type ToolCategory = "runtime" | "toolchain" | "developmentTool";
export type ToolEcosystem = "node" | "php" | "java" | "rust" | "git";

export type DetectionSource =
  | "processPath"
  | "nvmHome"
  | "nvmSymlink"
  | "phpHome"
  | "javaHome"
  | "cargoHome"
  | "userCargoBin"
  | "programFilesNode"
  | "programFilesPhp"
  | "programFilesGit"
  | "programFilesJava"
  | "programDataComposer";

export type EnvironmentInstallation = {
  executablePath: string;
  artifactPath: string | null;
  version: string | null;
  normalizedVersion: string | null;
  sources: DetectionSource[];
};

export type EnvironmentToolResult = {
  tool: EnvironmentToolId;
  label: string;
  category: ToolCategory;
  ecosystem: ToolEcosystem;
  status: DetectionStatus;
  installations: EnvironmentInstallation[];
  incomplete: boolean;
  notes: string[];
};

export type EnvironmentInventorySnapshot = {
  /** Unix timestamp in seconds, encoded as a string by the Rust command. */
  scannedAt: string;
  tools: EnvironmentToolResult[];
};

export function getDetectionStatusLabel(status: DetectionStatus): string {
  switch (status) {
    case "detected":
      return "Detected";
    case "notFound":
      return "Not found in approved locations";
    case "ambiguous":
      return "Multiple installations";
    case "inspectionError":
      return "Inspection incomplete";
  }
}

export function getToolEcosystemLabel(ecosystem: ToolEcosystem): string {
  switch (ecosystem) {
    case "node":
      return "Node.js";
    case "php":
      return "PHP";
    case "java":
      return "Java";
    case "rust":
      return "Rust";
    case "git":
      return "Git";
  }
}

export function getToolCategoryLabel(category: ToolCategory): string {
  switch (category) {
    case "runtime":
      return "Runtime";
    case "toolchain":
      return "Toolchain";
    case "developmentTool":
      return "Development tool";
  }
}

const detectionSourceLabels: Record<DetectionSource, string> = {
  processPath: "Process PATH",
  nvmHome: "NVM_HOME",
  nvmSymlink: "NVM_SYMLINK",
  phpHome: "PHP_HOME",
  javaHome: "JAVA_HOME",
  cargoHome: "CARGO_HOME",
  userCargoBin: "User .cargo/bin",
  programFilesNode: "Program Files · Node.js",
  programFilesPhp: "Program Files · PHP",
  programFilesGit: "Program Files · Git",
  programFilesJava: "Program Files · Java",
  programDataComposer: "ProgramData · Composer",
};

export function getDetectionSourceLabel(source: DetectionSource): string {
  return detectionSourceLabels[source];
}
