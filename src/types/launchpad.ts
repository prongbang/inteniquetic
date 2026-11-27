export interface ProjectLink {
  url: string
}

export interface Category {
  name: string
  nameTh: string
  description: string
  descriptionTh: string
  links: ProjectLink[]
}
