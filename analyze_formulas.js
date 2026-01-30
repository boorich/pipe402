// Smart Formula Analysis Script for Google Sheets
// This will find the most interesting/complex formulas and group them by pattern

function analyzeFormulas() {
  var ss = SpreadsheetApp.getActiveSpreadsheet();
  var sheets = ss.getSheets();
  var analysis = {
    complexFormulas: [],
    patterns: {},
    crossSheetReferences: [],
    conditionalLogic: [],
    lookupFormulas: []
  };
  
  console.log(`🔍 Analyzing ${sheets.length} sheets for interesting formulas...`);
  
  sheets.forEach(function(sheet, index) {
    console.log(`📋 Processing: ${sheet.getName()} (${index + 1}/${sheets.length})`);
    
    var range = sheet.getDataRange();
    if (range.getNumRows() === 0) return;
    
    var formulas = range.getFormulas();
    
    for(var i = 0; i < formulas.length; i++) {
      for(var j = 0; j < formulas[i].length; j++) {
        var formula = formulas[i][j];
        if (formula === '') continue;
        
        var cellRef = sheet.getRange(i+1, j+1).getA1Notation();
        var sheetName = sheet.getName();
        
        // Categorize formulas
        categorizeFormula(formula, sheetName, cellRef, analysis);
      }
    }
  });
  
  // Print summary
  printAnalysis(analysis);
  return analysis;
}

function categorizeFormula(formula, sheetName, cellRef, analysis) {
  var formulaInfo = {
    sheet: sheetName,
    cell: cellRef,
    formula: formula,
    length: formula.length
  };
  
  // 1. Complex formulas (long or nested)
  if (formula.length > 100 || countNesting(formula) > 3) {
    analysis.complexFormulas.push(formulaInfo);
  }
  
  // 2. Cross-sheet references
  if (formula.includes('!')) {
    analysis.crossSheetReferences.push(formulaInfo);
  }
  
  // 3. Conditional logic (IF statements)
  if (formula.includes('IF(')) {
    analysis.conditionalLogic.push(formulaInfo);
  }
  
  // 4. Lookup formulas
  if (formula.includes('VLOOKUP(') || formula.includes('INDEX(') || formula.includes('MATCH(')) {
    analysis.lookupFormulas.push(formulaInfo);
  }
  
  // 5. Pattern recognition
  var pattern = getFormulaPattern(formula);
  if (!analysis.patterns[pattern]) {
    analysis.patterns[pattern] = [];
  }
  analysis.patterns[pattern].push(formulaInfo);
}

function countNesting(formula) {
  var depth = 0;
  var maxDepth = 0;
  for (var i = 0; i < formula.length; i++) {
    if (formula[i] === '(') {
      depth++;
      maxDepth = Math.max(maxDepth, depth);
    } else if (formula[i] === ')') {
      depth--;
    }
  }
  return maxDepth;
}

function getFormulaPattern(formula) {
  // Simplify formula to pattern
  return formula
    .replace(/[A-Z]+\d+/g, 'CELL')  // Replace cell references
    .replace(/\d+/g, 'NUM')         // Replace numbers
    .replace(/"[^"]*"/g, 'TEXT')    // Replace text strings
    .substring(0, 50);              // Truncate for grouping
}

function printAnalysis(analysis) {
  console.log('\n🎯 FORMULA ANALYSIS RESULTS:');
  console.log('================================');
  
  console.log(`\n📊 SUMMARY:`);
  console.log(`• Complex formulas: ${analysis.complexFormulas.length}`);
  console.log(`• Cross-sheet references: ${analysis.crossSheetReferences.length}`);
  console.log(`• Conditional logic: ${analysis.conditionalLogic.length}`);
  console.log(`• Lookup formulas: ${analysis.lookupFormulas.length}`);
  console.log(`• Unique patterns: ${Object.keys(analysis.patterns).length}`);
  
  // Show most complex formulas
  console.log(`\n🧠 TOP 5 MOST COMPLEX FORMULAS:`);
  analysis.complexFormulas
    .sort((a, b) => b.length - a.length)
    .slice(0, 5)
    .forEach((f, i) => {
      console.log(`${i+1}. ${f.sheet}!${f.cell} (${f.length} chars)`);
      console.log(`   ${f.formula.substring(0, 100)}...`);
    });
  
  // Show cross-sheet patterns
  console.log(`\n🔗 CROSS-SHEET REFERENCE PATTERNS:`);
  var crossSheetPatterns = {};
  analysis.crossSheetReferences.forEach(f => {
    var sheets = (f.formula.match(/'[^']*'!/g) || []).map(s => s.replace(/[!']/g, ''));
    sheets.forEach(targetSheet => {
      if (!crossSheetPatterns[targetSheet]) crossSheetPatterns[targetSheet] = 0;
      crossSheetPatterns[targetSheet]++;
    });
  });
  
  Object.entries(crossSheetPatterns)
    .sort((a, b) => b[1] - a[1])
    .slice(0, 10)
    .forEach(([sheet, count]) => {
      console.log(`• ${sheet}: ${count} references`);
    });
  
  // Show most common patterns
  console.log(`\n🔄 MOST COMMON FORMULA PATTERNS:`);
  Object.entries(analysis.patterns)
    .sort((a, b) => b[1].length - a[1].length)
    .slice(0, 5)
    .forEach(([pattern, formulas]) => {
      console.log(`• Pattern (${formulas.length} instances): ${pattern}`);
    });
}

// Alternative: Focus on specific sheet
function analyzeCurrentSheet() {
  var sheet = SpreadsheetApp.getActiveSheet();
  console.log(`🔍 Analyzing current sheet: ${sheet.getName()}`);
  
  var range = sheet.getDataRange();
  var formulas = range.getFormulas();
  var interesting = [];
  
  for(var i = 0; i < formulas.length; i++) {
    for(var j = 0; j < formulas[i].length; j++) {
      var formula = formulas[i][j];
      if (formula !== '' && (formula.length > 50 || formula.includes('IF(') || formula.includes('!'))) {
        interesting.push({
          cell: sheet.getRange(i+1, j+1).getA1Notation(),
          formula: formula
        });
      }
    }
  }
  
  console.log(`Found ${interesting.length} interesting formulas:`);
  interesting.forEach((f, i) => {
    console.log(`${i+1}. ${f.cell}: ${f.formula}`);
  });
  
  return interesting;
}

