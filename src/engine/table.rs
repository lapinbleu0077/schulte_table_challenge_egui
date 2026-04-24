use rand::prelude::SliceRandom;
use std::collections::HashMap;

pub struct TableDimension {
    pub height: u8,
    pub width: u8,
}

#[derive(Default)]
pub enum TableType {
    TwoByTwo,
    ThreeByThree,
    #[default]
    FourByFour,
    FiveByFive,
    SixBySix,
    SevenBySeven,
    EightByEight,
    NineByNine,
    TenByTen,
}
pub struct CellProperties {
    pub cell_index: u8,
    pub value: u8,
    pub times_clicked: u32,
    pub success: bool,
}

pub struct ErrorCell {
    pub last_cell_index_on_error: u8,
    pub expires_at : f64
}

pub struct TableProperties {
    pub table_type: TableType,
    pub running_total: u8,
    pub last_error_cell: Option<ErrorCell>,
    pub cell_values: HashMap<u8, CellProperties>,
    pub is_ready: bool,
}

impl TableProperties {
    pub fn new() -> Self {
        Self {
            table_type: TableType::default(),
            last_error_cell: None,
            cell_values: Default::default(),
            running_total: 0,
            is_ready: false,
        }
    }

    pub fn table_type(mut self, table_type: TableType) -> Self {
        self.table_type = table_type;
        self.reset()
    }

    pub fn reset(mut self) -> Self {
        self.last_error_cell = None;
        self.randomize_existing_cells();
        self.is_ready = true;
        self
    }

    pub fn build(self) -> Self {
        self.reset()
    }

    pub fn randomize_existing_cells(&mut self) {
        self.cell_values = Self::random_existing_cell_properties(self.table_type.total_cells());
    }

    fn randomized_vec(total_cell_count: u8) -> Vec<u8> {
        let mut cells: Vec<u8> = (1..=total_cell_count).collect();
        let mut rng = rand::rng();
        cells.shuffle(&mut rng);
        cells
    }

    fn random_existing_cell_properties(total_cell_count: u8) -> HashMap<u8, CellProperties> {
        let mut cell_index = 0u8;

        Self::randomized_vec(total_cell_count)
            .into_iter()
            .map(|x| {
                cell_index += 1;
                (
                    cell_index,
                    CellProperties {
                        cell_index,
                        value: x,
                        times_clicked: 0,
                        success: false,
                    },
                )
            })
            .collect()
    }

    pub fn handle_cell_click(&mut self, cell_properties_index: u8) -> bool {
        let cell_properties = self
            .cell_values
            .get_mut(&cell_properties_index)
            .expect("Unable to get the cell properties using the index");
        cell_properties.times_clicked += 1;
        if cell_properties.value == (self.running_total + 1) {
            cell_properties.success = true;
            self.running_total += 1;
            return true;
        }
        false
    }
}

impl TableType {
    pub fn table_dimension(&self) -> TableDimension {
        match self {
            TableType::TwoByTwo => TableDimension {
                height: 2,
                width: 2,
            },
            TableType::ThreeByThree => TableDimension {
                height: 3,
                width: 3,
            },
            TableType::FourByFour => TableDimension {
                height: 4,
                width: 4,
            },
            TableType::FiveByFive => TableDimension {
                height: 5,
                width: 5,
            },
            TableType::SixBySix => TableDimension {
                height: 6,
                width: 6,
            },
            TableType::SevenBySeven => TableDimension {
                height: 7,
                width: 7,
            },
            TableType::EightByEight => TableDimension {
                height: 8,
                width: 8,
            },
            TableType::NineByNine => TableDimension {
                height: 9,
                width: 9,
            },
            TableType::TenByTen => TableDimension {
                height: 10,
                width: 10,
            },
        }
    }
    pub fn total_cells(&self) -> u8 {
        let height_width = self.table_dimension();
        height_width.height * height_width.width
    }
}
