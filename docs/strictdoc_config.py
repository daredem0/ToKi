from strictdoc.core.project_config import ProjectConfig


def create_config() -> ProjectConfig:
    # Keep review notes and proposed changes outside the requirements tree.
    return ProjectConfig(
        project_title="ToKi",
        include_doc_paths=["requirements/*.sdoc"],
    )
