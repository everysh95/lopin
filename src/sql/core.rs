use sqlparser::ast::{Expr, Value};

use crate::{Store, StoreLike, Table, TableAnyValue::{self, FloatValue, IntValue, StringValue, UintValue}};

pub fn value_map(value: Value) -> Option<TableAnyValue> {
    match value {
        Value::Number(s, _) => {
            if let Ok(v) = s.parse() {
                return Some(UintValue(v));
            }
            if let Ok(v) = s.parse() {
                return Some(IntValue(v));
            }
            if let Ok(v) = s.parse() {
                return Some(FloatValue(v));
            }
            None
        },
        Value::SingleQuotedString(s) => {
            Some(StringValue(s))
        },
        Value::Boolean(s) => {
            return Some(UintValue(if s {1} else {0}));
        },
        Value::Null => None,
        _ => None
    }
}

pub fn expr_only_map(expr: &Expr) -> Result<Option<TableAnyValue>,()>{
    match expr {
        Expr::Value(v) => {
            Ok(value_map(v.value.clone()))
        },
        Expr::BinaryOp { left, op, right } => {
            match op {
                sqlparser::ast::BinaryOperator::Plus => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv + rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv + rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv + rv)));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(StringValue(lv + &rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Minus => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv - rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv - rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv - rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Multiply => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv * rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv * rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv * rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Divide => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv / rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv / rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv / rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Modulo => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv % rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv % rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv % rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::StringConcat => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let lv = match lv {
                        IntValue(v) => v.to_string(),
                        UintValue(v) => v.to_string(),
                        FloatValue(v) => v.to_string(),
                        StringValue(s) => s,
                    };
                    let rv = match rv {
                        IntValue(v) => v.to_string(),
                        UintValue(v) => v.to_string(),
                        FloatValue(v) => v.to_string(),
                        StringValue(s) => s,
                    };
                    Ok(Some(StringValue(lv + &rv)))
                },
                sqlparser::ast::BinaryOperator::Gt => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv > rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv > rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv > rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv > rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Lt => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv < rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv < rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv < rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv < rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::GtEq => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv >= rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv >= rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv >= rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv >= rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::LtEq => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv <= rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv <= rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv <= rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv <= rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Eq => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv == rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv == rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv == rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv == rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::NotEq => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv != rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv != rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv != rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv != rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::And => {
                    let lv = expr_only_map(left.as_ref())?;
                    if is_true_any(lv) {
                        let rv = expr_only_map(right.as_ref())?;
                        if is_true_any(rv) {
                            Ok(Some(UintValue(1)))
                        } else {
                            Ok(Some(UintValue(0)))
                        }
                    } else {
                        Ok(Some(UintValue(0)))
                    }
                },
                sqlparser::ast::BinaryOperator::Or => {
                    let lv = expr_only_map(left.as_ref())?;
                    if is_true_any(lv) {
                        Ok(Some(UintValue(1)))
                    } else {
                        let rv = expr_only_map(right.as_ref())?;
                        if is_true_any(rv) {
                            Ok(Some(UintValue(1)))
                        } else {
                            Ok(Some(UintValue(0)))
                        }
                    }
                },
                sqlparser::ast::BinaryOperator::Xor => {
                    let lv = expr_only_map(left.as_ref())?;
                    if is_true_any(lv) {
                        let rv = expr_only_map(right.as_ref())?;
                        if is_true_any(rv) {
                            Ok(Some(UintValue(0)))
                        } else {
                            Ok(Some(UintValue(1)))
                        }
                    } else {
                        let rv = expr_only_map(right.as_ref())?;
                        if is_true_any(rv) {
                            Ok(Some(UintValue(1)))
                        } else {
                            Ok(Some(UintValue(0)))
                        }
                    }

                },
                sqlparser::ast::BinaryOperator::BitwiseOr => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(IntValue(lv as i64 | rv as i64)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv | rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv | rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::BitwiseAnd => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(IntValue(lv as i64 & rv as i64)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv & rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv & rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::BitwiseXor => {
                    let lv = expr_only_map(left.as_ref())?;
                    let rv = expr_only_map(right.as_ref())?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(IntValue(lv as i64 ^ rv as i64)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv ^ rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv ^ rv)));
                        }
                    }
                    Err(())
                },
                _ => {
                    Err(())
                }
            }
        },
        _ => {
            Err(())
        }
    }
}

pub fn expr_map(expr: &Expr, table: &Table, values: &Store<TableAnyValue>) -> Result<Option<TableAnyValue>,()>{
    match expr {
        Expr::Value(v) => {
            Ok(value_map(v.value.clone()))
        },
        Expr::Identifier(id_r) => {
            let col = id_r.value.clone();
            if let Some(id) = table.get_id_by_name(&col).get(0) {
                return Ok(values.select(id.clone()));
            }
            Err(())
        }
        Expr::BinaryOp { left, op, right } => {
            match op {
                sqlparser::ast::BinaryOperator::Plus => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv + rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv + rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv + rv)));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(StringValue(lv + &rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Minus => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv - rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv - rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv - rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Multiply => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv * rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv * rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv * rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Divide => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv / rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv / rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv / rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Modulo => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(FloatValue(lv % rv)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv % rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv % rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::StringConcat => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let lv = match lv {
                        IntValue(v) => v.to_string(),
                        UintValue(v) => v.to_string(),
                        FloatValue(v) => v.to_string(),
                        StringValue(s) => s,
                    };
                    let rv = match rv {
                        IntValue(v) => v.to_string(),
                        UintValue(v) => v.to_string(),
                        FloatValue(v) => v.to_string(),
                        StringValue(s) => s,
                    };
                    Ok(Some(StringValue(lv + &rv)))
                },
                sqlparser::ast::BinaryOperator::Gt => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv > rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv > rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv > rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv > rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Lt => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv < rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv < rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv < rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv < rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::GtEq => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv >= rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv >= rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv >= rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv >= rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::LtEq => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv <= rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv <= rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv <= rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv <= rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::Eq => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv == rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv == rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv == rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv == rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::NotEq => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(UintValue(if lv != rv {1} else {0})));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(UintValue(if lv != rv {1} else {0})));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(if lv != rv {1} else {0})));
                        }
                    }
                    if let StringValue(lv) = lv {
                        if let StringValue(rv) = rv {
                            return Ok(Some(UintValue(if lv != rv {1} else {0})));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::And => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    if is_true_any(lv) {
                        let rv = expr_map(right.as_ref(), table, values)?;
                        if is_true_any(rv) {
                            Ok(Some(UintValue(1)))
                        } else {
                            Ok(Some(UintValue(0)))
                        }
                    } else {
                        Ok(Some(UintValue(0)))
                    }
                },
                sqlparser::ast::BinaryOperator::Or => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    if is_true_any(lv) {
                        Ok(Some(UintValue(1)))
                    } else {
                        let rv = expr_map(right.as_ref(), table, values)?;
                        if is_true_any(rv) {
                            Ok(Some(UintValue(1)))
                        } else {
                            Ok(Some(UintValue(0)))
                        }
                    }
                },
                sqlparser::ast::BinaryOperator::Xor => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    if is_true_any(lv) {
                        let rv = expr_map(right.as_ref(), table, values)?;
                        if is_true_any(rv) {
                            Ok(Some(UintValue(0)))
                        } else {
                            Ok(Some(UintValue(1)))
                        }
                    } else {
                        let rv = expr_map(right.as_ref(), table, values)?;
                        if is_true_any(rv) {
                            Ok(Some(UintValue(1)))
                        } else {
                            Ok(Some(UintValue(0)))
                        }
                    }

                },
                sqlparser::ast::BinaryOperator::BitwiseOr => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(IntValue(lv as i64 | rv as i64)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv | rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv | rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::BitwiseAnd => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(IntValue(lv as i64 & rv as i64)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv & rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv & rv)));
                        }
                    }
                    Err(())
                },
                sqlparser::ast::BinaryOperator::BitwiseXor => {
                    let lv = expr_map(left.as_ref(), table, values)?;
                    let rv = expr_map(right.as_ref(), table, values)?;
                    if lv == None {
                        return Ok(None);
                    }
                    if rv == None {
                        return Ok(None);
                    }
                    let lv = lv.unwrap();
                    let rv = rv.unwrap();
                    let (lv,rv) = type_fix(lv, rv, true);
                    if let FloatValue(lv) = lv {
                        if let FloatValue(rv) = rv {
                            return Ok(Some(IntValue(lv as i64 ^ rv as i64)));
                        }
                    }
                    if let IntValue(lv) = lv {
                        if let IntValue(rv) = rv {
                            return Ok(Some(IntValue(lv ^ rv)));
                        }
                    }
                    if let UintValue(lv) = lv {
                        if let UintValue(rv) = rv {
                            return Ok(Some(UintValue(lv ^ rv)));
                        }
                    }
                    Err(())
                },
                _ => {
                    Err(())
                }
            }
        },
        _ => {
            Err(())
        }
    }
}

pub fn is_true_any(a : Option<TableAnyValue>) -> bool{
    match a {
        Some(a) => match a {
            IntValue(v) => v != 0,
            UintValue(v) => v != 0,
            FloatValue(v) => v != 0.0,
            StringValue(s) => s != "0",
        },
        None => false
    } 
}

fn type_fix(a: TableAnyValue,b: TableAnyValue,r: bool) -> (TableAnyValue,TableAnyValue) {
    match a {
        FloatValue(a) => {
            match b {
                FloatValue(b) => (FloatValue(a),FloatValue(b)),
                IntValue(b) => (FloatValue(a),FloatValue(b as f64)),
                UintValue(b) => (FloatValue(a),FloatValue(b as f64)),
                StringValue(b) => if r {
                    type_fix(FloatValue(a), try_parse_any(b), false)
                } else {
                    (StringValue(a.to_string()),StringValue(b))
                } ,
            }
        }
        IntValue(a) => {
            match b {
                FloatValue(b) => (FloatValue(a as f64),FloatValue(b)),
                IntValue(b) => (IntValue(a),IntValue(b)),
                UintValue(b) => (IntValue(a),IntValue(b as i64)),
                StringValue(b) => if r {
                    type_fix(IntValue(a), try_parse_any(b), false)
                } else {
                    (StringValue(a.to_string()),StringValue(b))
                } ,
            }
        },
        UintValue(a) => {
            match b {
                FloatValue(b) => (FloatValue(a as f64),FloatValue(b)),
                IntValue(b) => (IntValue(a as i64),IntValue(b)),
                UintValue(b) => (UintValue(a),UintValue(b)),
                StringValue(b) => if r {
                    type_fix(UintValue(a), try_parse_any(b), false)
                } else {
                    (StringValue(a.to_string()),StringValue(b))
                } ,
            }
        },
        StringValue(a) => {
            match b {
                StringValue(b) => (StringValue(a),StringValue(b)),
                _ => if r { type_fix(try_parse_any(a), b, false)
                } else {
                    match b {
                        FloatValue(b) => (StringValue(a),StringValue(b.to_string())),
                        IntValue(b) => (StringValue(a),StringValue(b.to_string())),
                        UintValue(b) => (StringValue(a),StringValue(b.to_string())),
                        _ => panic!()
                    }
                }
            }
        }
    }
}

fn try_parse_any(s: String) -> TableAnyValue {
    if let Ok(v) = s.parse() {
        return UintValue(v);
    }
    if let Ok(v) = s.parse() {
        return IntValue(v);
    }
    if let Ok(v) = s.parse() {
        return FloatValue(v);
    }
    StringValue(s)
}

