export const navigationItems = [
  {
    id: "overview",
    label: "Overview",
    shortLabel: "OV",
    description: "A high-level view of your developer environment.",
  },
  {
    id: "environment",
    label: "Environment",
    shortLabel: "EN",
    description: "Installed tools, runtimes, versions, and executable locations.",
  },
  {
    id: "runtime",
    label: "Runtime switching",
    shortLabel: "RT",
    description: "Select runtimes for DEM-launched processes or future user processes.",
  },
  {
    id: "requirements",
    label: "Requirements",
    shortLabel: "RQ",
    description: "Project runtime requirements compared with local capabilities.",
  },
] as const;

export type PageId = (typeof navigationItems)[number]["id"];

export const initialPage: PageId = "overview";

export function navigationReducer(currentPage: PageId, nextPage: PageId): PageId {
  return currentPage === nextPage ? currentPage : nextPage;
}

export function getPageDefinition(pageId: PageId) {
  return navigationItems.find((item) => item.id === pageId) ?? navigationItems[0];
}
