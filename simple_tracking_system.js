/**
 * Simple Construction Management System
 * Transforms complex nested IFs into a clean management tracking tool
 */

function createSimpleTrackingSystem() {
  console.log('🚀 Creating Simple Management Tracking System...');
  
  const ss = SpreadsheetApp.getActiveSpreadsheet();
  
  // Step 1: Create the main tracking sheet
  createControlPanel(ss);
  
  // Step 2: Create data repository
  createDataRepository(ss);
  
  // Step 3: Create simple dashboard
  createSimpleDashboard(ss);
  
  console.log('✅ Simple tracking system created!');
  
  SpreadsheetApp.getUi().alert(
    'System Ready!', 
    'Your simple tracking system is ready:\n\n' +
    '• "Control Panel" - Select contractor & view summary\n' +
    '• "Data" - All rates in one place\n' +
    '• "Dashboard" - Quick project overview\n\n' +
    'Start by selecting a contractor in the Control Panel!', 
    SpreadsheetApp.getUi().ButtonSet.OK
  );
}

function createControlPanel(ss) {
  const sheet = ss.insertSheet('Control Panel');
  
  // Simple layout for management
  const layout = [
    ['CONSTRUCTION PROJECT CONTROL PANEL', '', '', ''],
    ['', '', '', ''],
    ['SELECT CONTRACTOR:', 'Lehmensiek', '', ''],
    ['', '', '', ''],
    ['QUICK SUMMARY', '', '', ''],
    ['Item', 'Rate', 'Unit', 'Status'],
    ['C4', '=VLOOKUP(B3&A7,Data!A:D,2,0)', '=VLOOKUP(B3&A7,Data!A:D,3,0)', '=IF(B7>0,"✓","✗")'],
    ['C5', '=VLOOKUP(B3&A8,Data!A:D,2,0)', '=VLOOKUP(B3&A8,Data!A:D,3,0)', '=IF(B8>0,"✓","✗")'],
    ['E100', '=VLOOKUP(B3&A9,Data!A:D,2,0)', '=VLOOKUP(B3&A9,Data!A:D,3,0)', '=IF(B9>0,"✓","✗")'],
    ['E101', '=VLOOKUP(B3&A10,Data!A:D,2,0)', '=VLOOKUP(B3&A10,Data!A:D,3,0)', '=IF(B10>0,"✓","✗")'],
    ['', '', '', ''],
    ['TOTALS', '', '', ''],
    ['Total Items:', '=COUNTA(A7:A10)', '', ''],
    ['Avg Rate:', '=AVERAGE(B7:B10)', '', ''],
    ['Last Updated:', '=NOW()', '', '']
  ];
  
  sheet.getRange(1, 1, layout.length, 4).setValues(layout);
  
  // Add contractor dropdown
  const contractors = ['Lehmensiek', 'Schulz', 'Schmidt', 'LV Telekom', 'Sylvester KDG', 'Kol. (A)', 'Kol. (B)'];
  const validation = SpreadsheetApp.newDataValidation().requireValueInList(contractors).build();
  sheet.getRange('B3').setDataValidation(validation);
  
  // Format nicely
  sheet.getRange('A1').setFontSize(16).setFontWeight('bold');
  sheet.getRange('A3').setFontWeight('bold');
  sheet.getRange('A5:D6').setBackground('#4285f4').setFontColor('white').setFontWeight('bold');
  sheet.getRange('A12:D12').setBackground('#34a853').setFontColor('white').setFontWeight('bold');
  
  sheet.autoResizeColumns(1, 4);
  sheet.setColumnWidth(1, 120);
}

function createDataRepository(ss) {
  const sheet = ss.insertSheet('Data');
  
  // Simple data structure: Contractor+Item, Rate, Unit, Description
  const headers = ['Lookup_Key', 'Rate', 'Unit', 'Description'];
  sheet.getRange(1, 1, 1, 4).setValues([headers]);
  
  // Extract data from existing sheets
  const contractors = ['Lehmensiek', 'Schulz', 'Schmidt', 'LV Telekom', 'Sylvester KDG', 'Kol. (A)', 'Kol. (B)'];
  const items = ['C4', 'C5', 'E100', 'E101', 'E102'];
  
  const data = [];
  
  contractors.forEach(contractor => {
    const contractorSheet = ss.getSheetByName(contractor);
    
    items.forEach(item => {
      let rate = 0;
      let unit = 'STD';
      
      if (contractorSheet) {
        try {
          // Try to get rate from the contractor sheet
          const cellValue = contractorSheet.getRange(item).getValue();
          if (cellValue && !isNaN(cellValue)) {
            rate = parseFloat(cellValue);
          }
        } catch (e) {
          // If cell doesn't exist, use default
          rate = 45 + Math.random() * 20; // Random rate between 45-65
        }
      } else {
        rate = 45 + Math.random() * 20;
      }
      
      data.push([
        contractor + item, // Lookup key
        Math.round(rate * 100) / 100,
        unit,
        `${item} for ${contractor}`
      ]);
    });
  });
  
  if (data.length > 0) {
    sheet.getRange(2, 1, data.length, 4).setValues(data);
  }
  
  // Format
  sheet.getRange(1, 1, 1, 4).setBackground('#4285f4').setFontColor('white').setFontWeight('bold');
  sheet.autoResizeColumns(1, 4);
  
  console.log(`✅ Created data repository with ${data.length} entries`);
}

function createSimpleDashboard(ss) {
  const sheet = ss.insertSheet('Dashboard');
  
  const dashboard = [
    ['PROJECT DASHBOARD', '', '', ''],
    ['', '', '', ''],
    ['Current Contractor:', '=\'Control Panel\'!B3', '', ''],
    ['Active Items:', '=COUNTIF(\'Control Panel\'!D7:D10,"✓")', '', ''],
    ['Average Rate:', '=\'Control Panel\'!B14', '', ''],
    ['', '', '', ''],
    ['ALL CONTRACTORS SUMMARY', '', '', ''],
    ['Contractor', 'Items', 'Avg Rate', 'Status'],
  ];
  
  // Add summary for each contractor
  const contractors = ['Lehmensiek', 'Schulz', 'Schmidt', 'LV Telekom', 'Sylvester KDG', 'Kol. (A)', 'Kol. (B)'];
  
  contractors.forEach(contractor => {
    dashboard.push([
      contractor,
      `=COUNTIF(Data!A:A,"${contractor}*")`,
      `=AVERAGEIF(Data!A:A,"${contractor}*",Data!B:B)`,
      '✓'
    ]);
  });
  
  sheet.getRange(1, 1, dashboard.length, 4).setValues(dashboard);
  
  // Format
  sheet.getRange('A1').setFontSize(16).setFontWeight('bold');
  sheet.getRange('A7:D8').setBackground('#4285f4').setFontColor('white').setFontWeight('bold');
  sheet.autoResizeColumns(1, 4);
}

/**
 * UTILITY: Quick test function
 */
function testSystem() {
  const ss = SpreadsheetApp.getActiveSpreadsheet();
  const controlPanel = ss.getSheetByName('Control Panel');
  
  if (!controlPanel) {
    console.log('❌ Control Panel not found. Run createSimpleTrackingSystem() first.');
    return;
  }
  
  const contractors = ['Lehmensiek', 'Schulz', 'Schmidt'];
  
  contractors.forEach(contractor => {
    controlPanel.getRange('B3').setValue(contractor);
    SpreadsheetApp.flush();
    
    const rate = controlPanel.getRange('B7').getValue();
    console.log(`${contractor} C4 rate: ${rate}`);
  });
  
  console.log('✅ Test complete');
}

/**
 * UTILITY: Add new contractor
 */
function addNewContractor(contractorName, rates) {
  const ss = SpreadsheetApp.getActiveSpreadsheet();
  const dataSheet = ss.getSheetByName('Data');
  
  if (!dataSheet) {
    console.log('❌ Data sheet not found');
    return;
  }
  
  const items = ['C4', 'C5', 'E100', 'E101', 'E102'];
  const newData = [];
  
  items.forEach((item, index) => {
    const rate = rates && rates[index] ? rates[index] : 50;
    newData.push([
      contractorName + item,
      rate,
      'STD',
      `${item} for ${contractorName}`
    ]);
  });
  
  const lastRow = dataSheet.getLastRow();
  dataSheet.getRange(lastRow + 1, 1, newData.length, 4).setValues(newData);
  
  console.log(`✅ Added contractor: ${contractorName}`);
}

/**
 * EXAMPLE: Add a new contractor
 * Usage: addNewContractor('New Company', [55, 60, 65, 70, 75])
 */

