"""The plugin: where sqlfluff finds the rules of sqlfluff_relearn_rules.py."""
from sqlfluff.core.plugin import hookimpl
from sqlfluff.core.rules import BaseRule


@hookimpl
def get_rules() -> list[type[BaseRule]]:
    import sqlfluff_relearn_rules as r  # imported here: sqlfluff must have loaded every plugin first

    return [r.Rule_Relearn_RL01, r.Rule_Relearn_RL02, r.Rule_Relearn_RL03, r.Rule_Relearn_RL04, r.Rule_Relearn_RL05,
            r.Rule_Relearn_RL06, r.Rule_Relearn_RL07, r.Rule_Relearn_RL08, r.Rule_Relearn_RL09, r.Rule_Relearn_RL10,
            r.Rule_Relearn_RL11, r.Rule_Relearn_RL12]


@hookimpl
def get_configs_info() -> dict[str, dict[str, str]]:
    return {
        "unique_columns": {"definition": "Comma separated names of columns that no two rows share."},
        "wrapping_functions": {"definition": "Comma separated functions that hide a column from its index."},
    }


@hookimpl
def load_default_config() -> dict:
    return {"rules": {"relearn.page_order": {"unique_columns": "id,uuid,key"},
                      "relearn.function_on_column": {"wrapping_functions": "lower,upper,date,date_trunc,strftime,substr,substring,trim"}}}
