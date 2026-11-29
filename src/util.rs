use crate::{IDListLike, Store, StoreLike, Table, TableAnyValue};


pub fn show_table(table: Table) {
	let store = table.view();
	let mut ids = store.get_ids();
	ids.sort();
	let mut texts = vec![];
	let max_id = table.get_max_id();
	let col_texts: Vec<_> = table.get_ids().iter().map(|id| table.get_name(*id).unwrap()).collect();
	let mut max_len: Vec<_> = col_texts.iter().map(|r| r.len()).collect();
	for id in ids {
		let row = store.select(id).unwrap();
		let ids = 1..(max_id + 1);
		let row_texts: Vec<_> = ids.map(|id| {
			let v = row.select(id.clone());
			match v {
				None => "null".to_string(),
				Some(v) => {
					match v {
						TableAnyValue::IntValue(v) => v.to_string(),
						TableAnyValue::UintValue(v) => v.to_string(),
						TableAnyValue::FloatValue(v) => v.to_string(),
						TableAnyValue::StringValue(v) => format!(r#""{}""#,v),
					}
				}
			}
		}).collect();
		max_len = (0..max_len.len()).map(|r| 
			if max_len[r] < row_texts[r].len() {
				row_texts[r].len()
			} else {
				max_len[r]
			}
		).collect();
		texts.push(row_texts);
	}
	let col_padded: Vec<_> = (0..col_texts.len()).map(|i| format!("{:<width$}", col_texts[i], width = max_len[i])).collect();
	let col_sp: Vec<_> = (0..col_texts.len()).map(|i| format!(":{}", "-".repeat(max_len[i]-1))).collect();
	let mut text_padded:Vec<Vec<String>> = vec![];
	for text_unpad in texts {
		let text_padded_r: Vec<_> = (0..text_unpad.len()).map(|i| format!("{:<width$}", text_unpad[i], width = max_len[i])).collect();
		text_padded.push(text_padded_r);
	}
	println!("# {}", table.get_table_name());
	{
		let row_text = format!("|{}|",col_padded.join("|"));
		println!("{}",row_text);
	}
	{
		let row_text = format!("|{}|",col_sp.join("|"));
		println!("{}",row_text);
	}
	for row_texts in text_padded {
		let row_text = format!("|{}|",row_texts.join("|"));
		println!("{}",row_text);
	}
}

pub fn show_tables(store: Store<Table>) {
	let mut ids = store.get_ids();
	ids.sort();
	for id in ids {
		let table = store.select(id).unwrap();
		show_table(table);
	}
}